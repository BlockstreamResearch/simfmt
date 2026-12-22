use crate::config::InnerFmtConfig;

use super::FormattingError;

/// A language that simfmt can format.
///
/// Parsing and rendering are separate steps because `--verbose` reports their times separately.
pub(crate) trait LangFormatter {
    type Parsed<'src>;

    fn parse(source: &str) -> Result<Self::Parsed<'_>, Vec<FormattingError>>;

    fn render(parsed: &Self::Parsed<'_>, source: &str, config: &InnerFmtConfig)
    -> Result<String, Vec<FormattingError>>;
}
