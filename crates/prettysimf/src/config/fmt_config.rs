use std::cell::Cell;
use std::io::Write;

use crate::emitter::EmitterConfig;
use crate::utils::{EmitMode, Verbosity};

use super::config_type::ConfigType;
use super::create_config::create_config;
use super::options::{Color, NewlineStyle};

create_config! {
    layout {
        indent_width: usize = 4, "Number of spaces per tab";
        line_width: usize = 100, "Maximum width of each line";
        newline_style: NewlineStyle = NewlineStyle::Auto, "Unix or Windows line endings";
    }
    runtime {
        verbose: Verbosity = Verbosity::Quiet, "How much information to emit to the user";
        emit_mode: EmitMode = EmitMode::Files, "What data to emit and how";
        color: Color = Color::Auto, "Use colored output (if supported)";
        print_misformatted_file_names: bool = false, "Print names of mismatched files";
    }
}

impl std::fmt::Display for Verbosity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Verbosity::Quiet => write!(f, "Quiet"),
            Verbosity::Verbose => write!(f, "Verbose"),
        }
    }
}

impl std::fmt::Display for EmitMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EmitMode::Files => write!(f, "Files"),
            EmitMode::Stdout => write!(f, "Stdout"),
            EmitMode::Diff => write!(f, "Diff"),
        }
    }
}

impl FmtConfig {
    pub(crate) fn formatting_config(&self) -> InnerFmtConfig {
        InnerFmtConfig {
            indent_width: self.indent_width(),
            line_width: self.line_width(),
        }
    }

    pub(crate) fn get_emitter_conf(&self) -> EmitterConfig {
        EmitterConfig {
            print_misformatted_file_names: self.print_misformatted_file_names(),
            verbose: self.verbose(),
            color: self.color(),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct InnerFmtConfig {
    pub indent_width: usize,
    pub line_width: usize,
}

impl Default for InnerFmtConfig {
    fn default() -> Self {
        Self {
            indent_width: 4,
            line_width: 100,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_config_overrides_defaults_and_tracks_explicit_values() {
        let mut config = FmtConfig::default();
        config.apply_override(PartialConfig {
            indent_width: Some(2),
            verbose: Some(Verbosity::Verbose),
            ..PartialConfig::default()
        });

        assert!(config.was_set().indent_width());
        assert!(config.was_set().verbose());
        assert!(!config.was_set().line_width());
        assert_eq!(config.indent_width(), 2);
        assert_eq!(config.verbose(), Verbosity::Verbose);
    }

    #[test]
    fn used_options_only_contains_accessed_values() {
        let config = FmtConfig::default();
        let _ = config.indent_width();
        let _ = config.newline_style();

        assert_eq!(
            config.used_options(),
            PartialConfig {
                indent_width: Some(4),
                newline_style: Some(NewlineStyle::Auto),
                ..PartialConfig::default()
            }
        );
    }

    #[test]
    fn emitter_config_preserves_color() {
        let mut config = FmtConfig::default();
        config.set().color(Color::Always);

        assert_eq!(config.get_emitter_conf().color, Color::Always);
    }

    #[test]
    fn all_options_and_toml_omit_internal_controls() {
        let all_options = FmtConfig::default().all_options();
        assert_eq!(all_options.emit_mode, Some(EmitMode::Files));

        let toml = all_options.to_toml().unwrap();
        assert!(toml.contains("indent_width = 4"));
        assert!(toml.contains("newline_style = \"auto\""));
        assert!(!toml.contains("emit_mode"));
        assert!(!toml.contains("print_misformatted_file_names"));
        assert!(!toml.contains("color"));
    }

    #[test]
    fn language_tables_override_top_level_options() {
        let file: ConfigFile = toml::from_str(
            "indent_width = 2\nline_width = 80\nemit_mode = \"stdout\"\n\
             [simf]\nline_width = 90\n\
             [simpl]\nline_width = 120\nnewline_style = \"unix\"\n",
        )
        .unwrap();

        assert_eq!(
            file.get_simf_conf(),
            PartialConfig {
                indent_width: Some(2),
                line_width: Some(90),
                emit_mode: Some(EmitMode::Stdout),
                ..PartialConfig::default()
            }
        );
        assert_eq!(
            file.get_simpl_conf(),
            PartialConfig {
                indent_width: Some(2),
                line_width: Some(120),
                newline_style: Some(NewlineStyle::Unix),
                emit_mode: Some(EmitMode::Stdout),
                ..PartialConfig::default()
            }
        );
    }

    #[test]
    fn flat_file_gives_every_language_the_same_options() {
        let file: ConfigFile = toml::from_str("indent_width = 2\nverbose = \"verbose\"\n").unwrap();

        assert_eq!(file.get_simf_conf().indent_width, Some(2));
        assert_eq!(file.get_simf_conf().verbose, Some(Verbosity::Verbose));
        assert_eq!(file.get_simf_conf(), file.get_simpl_conf());
    }

    #[test]
    fn language_tables_accept_layout_options_only() {
        assert!(ConfigFile::is_valid_key("line_width"));
        assert!(ConfigFile::is_valid_key("emit_mode"));
        assert!(ConfigFile::is_valid_key("simf.line_width"));
        assert!(ConfigFile::is_valid_key("simpl.newline_style"));

        assert!(!ConfigFile::is_valid_key("foo"));
        assert!(!ConfigFile::is_valid_key("simpl.foo"));
        assert!(!ConfigFile::is_valid_key("simpl.emit_mode"));
        assert!(!ConfigFile::is_valid_key("other.line_width"));
    }
}
