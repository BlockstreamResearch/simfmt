use crate::config::InnerFmtConfig;

use super::parser::parse;
use super::program::format_program;

pub(crate) fn format(line_width: usize, source: &str) -> String {
    let config = InnerFmtConfig {
        indent_width: 4,
        line_width,
    };
    let program = parse(source).unwrap_or_else(|error| panic!("{error} in {source:?}"));

    format_program(&program, &config)
}

/// Checks that `source` is formatted as `expected`, and that `expected` stays as it is.
pub(crate) fn assert_format(line_width: usize, source: &str, expected: &str) {
    let formatted = format(line_width, source);
    assert_eq!(formatted, expected, "\nsource:\n{source}\nformatted:\n{formatted}");

    let again = format(line_width, &formatted);
    assert_eq!(again, expected, "the second run changed the text to:\n{again}");
}
