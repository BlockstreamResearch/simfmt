use prettysimf::driver::{EmitMode, FmtConfig, FormatInput, FormatterSession, Language, PartialConfig};
use prettysimf::{FormatOptions, NewlineStyle, PrettySimfError, pretty_simf_please, pretty_simpl_please};

const SOURCE: &str = "fn main(){assert!(jet::eq_1(param::FLAG,witness::BIT));}";
const FORMATTED_SOURCE: &str = "fn main() {
    assert!(jet::eq_1(param::FLAG, witness::BIT));
}
";

const SIMPL_SOURCE: &str = "main:=comp(pair iden unit)unit:1->1";
const FORMATTED_SIMPL_SOURCE: &str = "main := comp (pair iden unit) unit : 1 -> 1\n";

#[test]
fn simple_api_formats_text() {
    let formatted = pretty_simf_please(SOURCE.to_owned(), FormatOptions::default()).unwrap();
    assert_eq!(formatted, FORMATTED_SOURCE);
}

#[test]
fn driver_api_formats_with_shared_configuration() {
    let mut config = FmtConfig::default();
    config.apply_override(PartialConfig {
        emit_mode: Some(EmitMode::Stdout),
        ..PartialConfig::default()
    });
    let mut output = Vec::new();
    {
        let mut session = FormatterSession::new(config, Some(&mut output));

        session.format_and_emit_report(FormatInput::Text(SOURCE.to_owned()));

        assert!(session.has_no_errors());
        assert!(session.used_options().line_width.is_some());
    }
    assert_eq!(String::from_utf8(output).unwrap(), FORMATTED_SOURCE);
}

#[test]
fn simple_api_formats_simplicity_text() {
    let formatted = pretty_simpl_please(SIMPL_SOURCE, FormatOptions::default()).unwrap();
    assert_eq!(formatted, FORMATTED_SIMPL_SOURCE);
}

#[test]
fn simple_api_applies_options_to_simplicity() {
    let options = FormatOptions {
        indent_width: 2,
        line_width: 20,
        newline_style: NewlineStyle::Windows,
    };

    let formatted = pretty_simpl_please(SIMPL_SOURCE, options).unwrap();

    assert_eq!(
        formatted,
        "main := comp\r\n  (pair iden unit)\r\n  unit\r\n  : 1 -> 1\r\n"
    );
}

#[test]
fn simple_api_reports_simplicity_errors_with_a_snippet() {
    let error = pretty_simpl_please("main := comp unit", FormatOptions::default()).unwrap_err();

    let PrettySimfError::FormatError(message) = error else {
        panic!("unexpected error: {error}");
    };
    assert!(
        message.contains("expected an expression, found the end of the file"),
        "{message}"
    );
    assert!(message.contains("--> <stdin>:1:18"), "{message}");
}

#[test]
fn driver_api_formats_the_chosen_language() {
    let mut config = FmtConfig::default();
    config.set().emit_mode(EmitMode::Stdout);
    let mut output = Vec::new();
    {
        let mut session = FormatterSession::new(config, Some(&mut output)).with_language(Language::Simpl);

        session.format_and_emit_report(FormatInput::Text(SIMPL_SOURCE.to_owned()));

        assert!(session.has_no_errors());
    }
    assert_eq!(String::from_utf8(output).unwrap(), FORMATTED_SIMPL_SOURCE);
}
