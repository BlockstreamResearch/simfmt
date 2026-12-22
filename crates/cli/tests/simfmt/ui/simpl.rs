use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use simplicity::human_encoding::Forest;
use simplicity::jet::{Bitcoin, Core, Elements, Jet};

use crate::simfmt;

use super::{assert_failing_fixture, assert_fixture};

const UNFORMATTED: &str = "main:=comp  unit unit";

/// Checks that formatting keeps the root names and their CMRs.
fn assert_same_roots<J: Jet>(name: &str) {
    let source = roots::<J>(&format!("source/simpl/{name}.simpl"));
    let target = roots::<J>(&format!("target/simpl/{name}.simpl"));

    assert!(!source.is_empty(), "`{name}` has no roots");
    assert_eq!(source, target, "formatting changed the roots of `{name}`");
}

fn roots<J: Jet>(file: &str) -> BTreeMap<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests").join(file);
    let source = fs::read_to_string(&path).unwrap_or_else(|error| panic!("failed to read {file}: {error}"));
    let forest = Forest::parse::<J>(&source).unwrap_or_else(|error| panic!("failed to parse {file}: {error}"));

    forest
        .roots()
        .iter()
        .map(|(name, node)| (name.to_string(), node.cmr().to_string()))
        .collect()
}

/// Writes `files` into a new directory for the test called `test`.
fn directory_with(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let directory = Path::new(env!("CARGO_TARGET_TMPDIR")).join("simpl").join(test);
    fs::create_dir_all(&directory).unwrap();
    for (name, content) in files {
        fs::write(directory.join(name), content).unwrap();
    }

    directory
}

/// Formats `source` with `args` to stdout, and returns stdout.
fn format_to_stdout(test: &str, config: &str, source: &str, args: &[&str]) -> String {
    let directory = directory_with(test, &[("simfmt.toml", config), ("input", source)]);
    let input = directory.join("input");

    let (status, stdout, stderr) = simfmt(&[&["--emit", "stdout", input.to_str().unwrap()], args].concat());
    assert!(status.success(), "{stderr}");
    assert!(stderr.is_empty(), "{stderr}");

    stdout
}

/// Every fixture lists the jet sets that it is checked with.
macro_rules! simpl_ui_tests {
    ($($name:ident: [$($jets:ident),*],)+) => {
        $(
            #[test]
            fn $name() {
                let source = concat!("source/simpl/", stringify!($name), ".simpl");
                let target = concat!("target/simpl/", stringify!($name), ".simpl");

                assert_fixture(source, target, &["--simpl"]);
                assert_fixture(target, target, &["--simpl"]);

                $(assert_same_roots::<$jets>(stringify!($name));)*
            }
        )+
    };
}

simpl_ui_tests! {
    assertions: [Core, Bitcoin, Elements],
    bip340: [Core, Bitcoin, Elements],
    bitcoin_jets: [Bitcoin],
    choose: [Core, Bitcoin, Elements],
    // `Forest` returns no roots for programs with CMR literals
    cmr_literals: [],
    comments: [Core, Bitcoin, Elements],
    disconnect: [Core, Bitcoin, Elements],
    elements_jets: [Elements],
    eq_plus_one: [Core, Bitcoin, Elements],
    equal32: [Core, Bitcoin, Elements],
    fail: [Core, Bitcoin, Elements],
    fixpoint: [Core, Bitcoin, Elements],
    identity: [Core, Bitcoin, Elements],
    long_lines: [Core, Bitcoin, Elements],
    optional_types: [Core, Bitcoin, Elements],
    // Uses a witness twice, which `Forest` rejects
    twowit: [],
}

#[test]
fn bad_character_fails() {
    let file = "errorneous/bad_character.simpl";
    assert_failing_fixture(&format!("source/{file}"), &format!("target/{file}"), &["--simpl"]);
}

#[test]
fn missing_argument_fails() {
    let file = "errorneous/missing_argument.simpl";
    assert_failing_fixture(&format!("source/{file}"), &format!("target/{file}"), &["--simpl"]);
}

#[test]
fn simplicity_without_the_flag_fails() {
    let file = "target/simpl/fixpoint.simpl";
    assert_failing_fixture(file, file, &[]);
}

#[test]
fn errors_show_a_snippet() {
    let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/source/errorneous/missing_argument.simpl");

    let (_, _, stderr) = simfmt(&["--simpl", input.to_str().unwrap()]);

    assert!(stderr.contains("expected an expression, found `:`"), "{stderr}");
    assert!(stderr.contains("missing_argument.simpl:2:19"), "{stderr}");
    assert!(stderr.contains("2 | main := comp unit : 1 -> 1"), "{stderr}");
}

#[test]
fn files_are_formatted_in_place_and_checked() {
    let directory = directory_with("in_place", &[("input.simpl", UNFORMATTED)]);
    let input = directory.join("input.simpl");
    let input_arg = input.to_str().unwrap();

    assert!(!simfmt(&["--simpl", "--check", input_arg]).0.success());
    assert_eq!(fs::read_to_string(&input).unwrap(), UNFORMATTED);

    assert!(simfmt(&["--simpl", input_arg]).0.success());
    assert_eq!(fs::read_to_string(&input).unwrap(), "main := comp unit unit\n");
    assert!(simfmt(&["--simpl", "--check", input_arg]).0.success());
}

#[test]
fn aliases_choose_the_same_language() {
    let simf = "fn main(){}";

    assert_eq!(
        format_to_stdout("simpl", "", UNFORMATTED, &["--simpl"]),
        format_to_stdout("simplicity", "", UNFORMATTED, &["--simplicity"]),
    );
    assert_eq!(
        format_to_stdout("default", "", simf, &[]),
        format_to_stdout("simf", "", simf, &["--simf"]),
    );
    assert_eq!(
        format_to_stdout("default", "", simf, &[]),
        format_to_stdout("simplicityhl", "", simf, &["--simplicityhl"]),
    );
}

#[test]
fn both_languages_are_rejected() {
    let (status, stdout, stderr) = simfmt(&["--simf", "--simpl", "input"]);

    assert!(!status.success());
    assert!(stdout.is_empty(), "{stdout}");
    assert!(stderr.contains("Can't use both `--simf` and `--simpl`"), "{stderr}");
}

#[test]
fn simpl_table_applies_to_simplicity_only() {
    let config = "[simpl]\nindent_width = 2\nline_width = 20\n";

    let simpl = format_to_stdout("simpl_table", config, UNFORMATTED, &["--simpl"]);
    let simf = format_to_stdout("simf_table", config, "fn main(){assert!(true);}", &[]);

    assert_eq!(simpl, "main := comp\n  unit\n  unit\n");
    assert_eq!(simf, "fn main() {\n    assert!(true);\n}\n");
}
