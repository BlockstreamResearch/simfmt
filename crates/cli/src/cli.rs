use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write, stdout};
use std::path::{Path, PathBuf};
use std::{env, io};

use anyhow::format_err;
use getopts::{Matches, Options};
use prettysimf::driver::{
    Color, EmitMode, FmtConfig, FormatInput, FormatterSession, Language, PartialConfig, Verbosity,
};
use tracing::debug;

use crate::config::load_config;
use crate::error::OperationError;

/// Simfmt operations.
enum Operation {
    /// Format files and their child modules.
    Format {
        files: Vec<PathBuf>,
        minimal_config_path: Option<String>,
    },
    /// Print the help message.
    Help(HelpOp),
    /// Print version information
    Version,
    /// Output default config to a file, or stdout if None
    ConfigOutputDefault { path: Option<String> },
    /// Output current config (as if formatting to a file) to stdout
    ConfigOutputCurrent { path: Option<String> },
    /// No file specified, read from stdin
    Stdin { input: String },
}

/// Arguments to `--help`
enum HelpOp {
    None,
    Config,
}

/// Builds the command-line option parser used by the `simfmt` binary.
#[must_use]
pub fn make_opts() -> Options {
    let mut opts = Options::new();

    opts.optflag("", "simf", "Format SimplicityHL, which is the default");
    opts.optflag("", "simplicityhl", "Same as `--simf`");
    opts.optflag("", "simpl", "Format Simplicity");
    opts.optflag("", "simplicity", "Same as `--simpl`");
    opts.optopt("", "emit", "What data to emit and how", "[files|stdout]");
    opts.optopt(
        "",
        "config-path",
        "Recursively searches the given path for the simfmt.toml config file. If not \
         found reverts to the input file path",
        "[Path for the configuration file]",
    );
    opts.optopt("", "color", "Use colored output (if supported)", "[always|never|auto]");
    opts.optopt(
        "",
        "print-config",
        "Dumps a default, current, or minimal config to PATH. A minimal config is the \
         subset of the current config file used for formatting the current program. \
         `current` writes to stdout current config as if formatting the file at PATH.",
        "[default|current|minimal] PATH",
    );
    opts.optflag(
        "l",
        "files-with-diff",
        "Prints the names of mismatched files that were formatted. Prints the names of \
         files that would be formatted when used with `--check` mode. ",
    );
    opts.optflag("", "check", "Run in check mode without modifying files");
    opts.optmulti(
        "",
        "config",
        "Set options from command line. These settings take priority over .simfmt.toml",
        "[key1=val1,key2=val2...]",
    );

    opts.optflag("v", "verbose", "Print verbose output");
    opts.optflag("q", "quiet", "Print less output");
    opts.optflag("V", "version", "Show version information");
    opts.optflagopt(
        "h",
        "help",
        "Show this message or help about a specific topic: `config`",
        "=TOPIC",
    );

    opts
}

/// Parsed command line options.
#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
struct GetOptsOptions {
    language: Language,
    quiet: bool,
    verbose: bool,
    config_path: Option<PathBuf>,
    inline_config: HashMap<String, String>,
    emit_mode: Option<EmitMode>,
    check: bool,
    color: Option<Color>,
    print_misformatted_file_names: bool,
}

impl GetOptsOptions {
    const EMIT_MODES: [EmitMode; 2] = [EmitMode::Files, EmitMode::Stdout];

    #[allow(clippy::field_reassign_with_default)]
    fn from_matches(matches: &Matches) -> anyhow::Result<GetOptsOptions> {
        let mut options = GetOptsOptions::default();
        options.language = language_from_matches(matches)?;
        options.verbose = matches.opt_present("verbose");
        options.quiet = matches.opt_present("quiet");
        if options.verbose && options.quiet {
            return Err(format_err!("Can't use both `--verbose` and `--quiet`"));
        }

        options.config_path = matches.opt_str("config-path").map(PathBuf::from);

        options.inline_config = matches
            .opt_strs("config")
            .iter()
            .flat_map(|config| config.split(','))
            .map(|key_val| match key_val.char_indices().find(|(_, ch)| *ch == '=') {
                Some((middle, _)) => {
                    let (key, val) = (&key_val[..middle], &key_val[middle + 1..]);
                    if FmtConfig::is_valid_key_val(key, val) {
                        Ok((key.to_string(), val.to_string()))
                    } else {
                        Err(format_err!("invalid key=val pair: `{key_val}`"))
                    }
                }

                None => Err(format_err!(
                    "--config expects comma-separated list of key=val pairs, found `{key_val}`"
                )),
            })
            .collect::<anyhow::Result<HashMap<_, _>, _>>()?;

        options.check = matches.opt_present("check");
        if let Some(ref emit_str) = matches.opt_str("emit") {
            if options.check {
                return Err(format_err!("Invalid to use `--emit` and `--check`"));
            }

            options.emit_mode = Some(emit_mode_from_emit_str(emit_str)?);
        }

        if let Some(ref color) = matches.opt_str("color") {
            match color.parse::<Color>() {
                Ok(c) => options.color = Some(c),
                _ => return Err(format_err!("Invalid color: {color}")),
            }
        }

        options.print_misformatted_file_names = matches.opt_present("files-with-diff");

        if let Some(ref emit_mode) = options.emit_mode
            && !GetOptsOptions::EMIT_MODES.contains(emit_mode)
        {
            return Err(format_err!(
                "Invalid value for `--emit'. {emit_mode} isn't in an acceptable emit mode list.",
            ));
        }

        Ok(options)
    }

    fn to_partial_config(&self) -> anyhow::Result<PartialConfig> {
        let mut config = PartialConfig::default();
        if self.verbose {
            config.verbose = Some(Verbosity::Verbose);
        } else if self.quiet {
            config.verbose = Some(Verbosity::Quiet);
        }
        if self.check {
            config.emit_mode = Some(EmitMode::Diff);
        } else if let Some(emit_mode) = self.emit_mode {
            config.emit_mode = Some(emit_mode);
        }
        if let Some(color) = self.color {
            config.color = Some(color);
        }
        if self.print_misformatted_file_names {
            config.print_misformatted_file_names = Some(true);
        }

        // Inline config overrides from --config
        for (key, val) in &self.inline_config {
            let _ = config.override_value(key, val);
        }

        let checked_config = self.check_config_validity(config)?;

        Ok(checked_config)
    }

    fn check_config_validity(&self, config: PartialConfig) -> anyhow::Result<PartialConfig> {
        if self.check
            && let Some(emit_mode) = config.emit_mode
            && EmitMode::Diff != emit_mode
        {
            return Err(anyhow::anyhow!(
                "Provided incorrect config: emit mode cannot deviate from [{}], [{emit_mode}] in `--check` mode.",
                EmitMode::Diff
            ));
        }

        Ok(config)
    }

    fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }
}

/// Parses the current process arguments, executes the selected operation, and
/// returns its process exit code.
///
/// # Errors
///
/// Returns an error when arguments or configuration values are invalid, a
/// configuration file cannot be loaded, or command output cannot be written.
pub fn execute(opts: &Options) -> anyhow::Result<i32> {
    let matches = opts.parse(env::args().skip(1))?;
    let options = GetOptsOptions::from_matches(&matches)?;
    debug!(?options, "command line parsed");

    match determine_operation(&matches)? {
        Operation::Help(HelpOp::None) => {
            print_usage_to_stdout(opts, "");
            Ok(0)
        }
        Operation::Help(HelpOp::Config) => {
            FmtConfig::print_docs(&mut stdout());
            Ok(0)
        }
        Operation::Version => {
            print_version();
            Ok(0)
        }
        Operation::ConfigOutputDefault { path } => {
            let toml = FmtConfig::default().all_options().to_toml()?;
            if let Some(path) = path {
                let mut file = File::create(path)?;
                file.write_all(toml.as_bytes())?;
            } else {
                io::stdout().write_all(toml.as_bytes())?;
            }
            Ok(0)
        }
        Operation::ConfigOutputCurrent { path } => {
            let Some(path) = path else {
                return Err(format_err!("PATH required for `--print-config current`"));
            };

            let file = PathBuf::from(path);
            let file = file.canonicalize().unwrap_or(file);
            let input_path = file.parent().unwrap_or(Path::new("."));

            let (config, _) = load_config(
                options.language,
                Some(input_path),
                options.config_path(),
                Some(options.to_partial_config()?),
            )?;
            let toml = config.all_options().to_toml()?;
            io::stdout().write_all(toml.as_bytes())?;

            Ok(0)
        }
        Operation::Stdin { input } => {
            let (mut config, _) = load_config(
                options.language,
                Some(Path::new(".")),
                options.config_path(),
                Some(options.to_partial_config()?),
            )?;

            if options.check {
                config.set().emit_mode(EmitMode::Diff);
            } else if let Some(emit_mode) = options.emit_mode {
                if emit_mode == EmitMode::Files {
                    return Err(OperationError::StdinBadEmit(emit_mode).into());
                }
            } else {
                config.set().emit_mode(EmitMode::Stdout);
            }

            Ok(format_string(input, config, options.language))
        }
        Operation::Format {
            files,
            minimal_config_path,
        } => format(files, minimal_config_path, &options),
    }
}

fn format_string(input: String, config: FmtConfig, language: Language) -> i32 {
    let out = &mut io::stdout();
    let mut session = FormatterSession::new(config, Some(out)).with_language(language);

    session.format_and_emit_report(FormatInput::Text(input));

    #[allow(clippy::bool_to_int_with_if)]
    let exit_code = if session.has_no_errors() { 0 } else { 1 };
    exit_code
}

fn format(files: Vec<PathBuf>, minimal_config_path: Option<String>, options: &GetOptsOptions) -> anyhow::Result<i32> {
    let out = &mut io::stdout();
    let cli_config = options.to_partial_config()?;
    let explicit_config_path = options.config_path();
    let mut minimal_config = PartialConfig::default();
    let mut has_errors = false;

    for file in files {
        if !file.exists() {
            eprintln!("Error: file `{}` does not exist", file.display());
            has_errors = true;
        } else if file.is_dir() {
            eprintln!("Error: `{}` is a directory", file.display());
            has_errors = true;
        } else {
            let input_path = if explicit_config_path.is_some() {
                None
            } else {
                Some(file.parent().unwrap_or(Path::new(".")))
            };

            let (local_config, config_path) = load_config(
                options.language,
                input_path,
                explicit_config_path,
                Some(cli_config.clone()),
            )?;

            if local_config.verbose() == Verbosity::Verbose
                && let Some(path) = config_path
            {
                println!("Using simfmt config file {} for {}", path.display(), file.display());
            }

            let mut session = FormatterSession::new(local_config, Some(out)).with_language(options.language);
            session.format_and_emit_report(FormatInput::File(file));

            minimal_config.merge_from(&session.used_options());
            has_errors |= !session.has_no_errors();
        }
    }

    if let Some(path) = minimal_config_path {
        let toml = minimal_config.to_toml()?;
        let mut file = File::create(path)?;
        file.write_all(toml.as_bytes())?;
    }

    #[allow(clippy::bool_to_int_with_if)]
    let exit_code = if has_errors { 1 } else { 0 };
    Ok(exit_code)
}

fn print_usage_to_stdout(opts: &Options, reason: &str) {
    let sep = if reason.is_empty() {
        String::new()
    } else {
        format!("{reason}\n\n")
    };
    let msg = format!("{sep}Format SimplicityHL and Simplicity code\n\nusage: simfmt [options] <file>...");
    println!("{}", opts.usage(&msg));
}

fn print_version() {
    let version_number = option_env!("CARGO_PKG_VERSION").unwrap_or("unknown");
    let commit_info = include_str!(concat!(env!("OUT_DIR"), "/commit-info.txt"));

    if commit_info.is_empty() {
        println!("simfmt {version_number}");
    } else {
        println!("simfmt {version_number} - {commit_info}");
    }
}

fn determine_operation(matches: &Matches) -> anyhow::Result<Operation, OperationError> {
    if matches.opt_present("h") {
        let Some(topic) = matches.opt_str("h") else {
            return Ok(Operation::Help(HelpOp::None));
        };

        return match topic.as_str() {
            "config" => Ok(Operation::Help(HelpOp::Config)),
            _ => Err(OperationError::UnknownHelpTopic(topic)),
        };
    }
    let mut free_matches = matches.free.iter().filter(|x| !x.is_empty());

    let mut minimal_config_path = None;
    if let Some(kind) = matches.opt_str("print-config") {
        let path = free_matches.next().cloned();
        match kind.as_str() {
            "default" => return Ok(Operation::ConfigOutputDefault { path }),
            "current" => return Ok(Operation::ConfigOutputCurrent { path }),
            "minimal" => {
                minimal_config_path = path;
                if minimal_config_path.is_none() {
                    eprintln!("WARNING: PATH required for `--print-config minimal`.");
                }
            }
            _ => {
                return Err(OperationError::UnknownPrintConfigTopic(kind));
            }
        }
    }

    if matches.opt_present("version") {
        return Ok(Operation::Version);
    }

    let files: Vec<_> = free_matches
        .map(|s| {
            let p = PathBuf::from(s);
            p.canonicalize().unwrap_or(p)
        })
        .collect();

    // if no file argument is supplied, read from stdin
    if files.is_empty() {
        if minimal_config_path.is_some() {
            return Err(OperationError::MinimalPathWithStdin);
        }
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer)?;

        return Ok(Operation::Stdin { input: buffer });
    }

    Ok(Operation::Format {
        files,
        minimal_config_path,
    })
}

fn language_from_matches(matches: &Matches) -> anyhow::Result<Language> {
    let is_simf = matches.opt_present("simf") || matches.opt_present("simplicityhl");
    let is_simpl = matches.opt_present("simpl") || matches.opt_present("simplicity");

    match (is_simf, is_simpl) {
        (true, true) => Err(format_err!("Can't use both `--simf` and `--simpl`")),
        (_, false) => Ok(Language::Simf),
        (false, true) => Ok(Language::Simpl),
    }
}

fn emit_mode_from_emit_str(emit_str: &str) -> anyhow::Result<EmitMode> {
    match emit_str {
        "files" => Ok(EmitMode::Files),
        "stdout" => Ok(EmitMode::Stdout),
        _ => Err(format_err!("Invalid value for `--emit`")),
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    use prettysimf::NewlineStyle;

    use super::*;

    fn partial_config_from_args(args: &[&str]) -> anyhow::Result<PartialConfig> {
        let matches = make_opts().parse(args.iter().copied())?;
        GetOptsOptions::from_matches(&matches)?.to_partial_config()
    }

    #[test]
    fn minimal_config_is_collected_after_formatting() {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock is before the Unix epoch")
            .as_nanos();
        let directory = env::temp_dir().join(format!("simfmt-cli-test-{}-{timestamp}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();

        let source = directory.join("input.simf");
        let minimal_config = directory.join("minimal.toml");
        fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/source/real_contracts/single_bit.simf"),
            &source,
        )
        .unwrap();

        let options = GetOptsOptions {
            emit_mode: Some(EmitMode::Stdout),
            ..GetOptsOptions::default()
        };
        assert_eq!(
            format(vec![source], Some(minimal_config.display().to_string()), &options).unwrap(),
            0
        );

        let toml = fs::read_to_string(&minimal_config).unwrap();
        assert!(toml.contains("indent_width"));
        assert!(toml.contains("line_width"));
        assert!(toml.contains("newline_style"));
        assert!(!toml.contains("emit_mode"));

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn language_flags_choose_the_language() {
        let language = |args: &[&str]| language_from_matches(&make_opts().parse(args).unwrap());

        assert_eq!(language(&[]).unwrap(), Language::Simf);
        for flag in ["--simf", "--simplicityhl"] {
            assert_eq!(language(&[flag]).unwrap(), Language::Simf);
        }
        for flag in ["--simpl", "--simplicity"] {
            assert_eq!(language(&[flag]).unwrap(), Language::Simpl);
        }
        assert!(language(&["--simplicityhl", "--simpl"]).is_err());
    }

    #[test]
    fn default_options_create_empty_partial_config() {
        assert_eq!(partial_config_from_args(&[]).unwrap(), PartialConfig::default());
    }

    #[test]
    fn cli_options_create_expected_partial_config() {
        let actual = partial_config_from_args(&[
            "--verbose",
            "--emit",
            "stdout",
            "--color",
            "auto",
            "--files-with-diff",
            "--config",
            "indent_width=7,line_width=150,newline_style=Windows",
        ])
        .unwrap();
        let expected = PartialConfig {
            indent_width: Some(7),
            line_width: Some(150),
            verbose: Some(Verbosity::Verbose),
            emit_mode: Some(EmitMode::Stdout),
            newline_style: Some(NewlineStyle::Windows),
            color: Some(Color::Auto),
            print_misformatted_file_names: Some(true),
        };

        assert_eq!(actual, expected);
    }

    #[test]
    fn dedicated_flags_override_with_error_conflicting_inline_config() {
        let actual = partial_config_from_args(&[
            "--quiet",
            "--check",
            "--color",
            "auto",
            "--files-with-diff",
            "--config",
            "verbose=verbose,emit_mode=files,color=always,print_misformatted_file_names=false",
        ]);

        // i.e. errors when we have `check` and `emit_mode=files`
        assert!(actual.is_err());
        assert!(actual.err().unwrap().to_string().contains("incorrect config"));
    }

    #[test]
    fn dedicated_flags_override_conflicting_inline_config() {
        let actual = partial_config_from_args(&[
            "--quiet",
            "--check",
            "--color",
            "auto",
            "--files-with-diff",
            "--config",
            "verbose=verbose,emit_mode=diff,color=always,print_misformatted_file_names=false",
        ])
        .unwrap();
        let expected = PartialConfig {
            verbose: Some(Verbosity::Verbose),
            emit_mode: Some(EmitMode::Diff),
            color: Some(Color::Always),
            print_misformatted_file_names: Some(false),
            ..PartialConfig::default()
        };

        assert_eq!(actual, expected);
    }
}
