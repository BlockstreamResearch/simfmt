use simplicityhl::UnstableFeatures;
use simplicityhl::error::{Diagnostic, DiagnosticManager};
use simplicityhl::parse::{ParsedSource, Program};

use crate::config::InnerFmtConfig;
use crate::error::ErrorKind;
use crate::fmt_processor::{FormattingError, LangFormatter};

use super::fmt::format_program;

/// Formats `SimplicityHL` (`.simf`).
pub(crate) struct SimfFormatter;

impl LangFormatter for SimfFormatter {
    type Parsed<'src> = ParsedSource<'src>;

    fn parse(source: &str) -> Result<Self::Parsed<'_>, Vec<FormattingError>> {
        let mut diagnostics_manager = DiagnosticManager::default();
        let parsed = Program::parse_with_errors_for_fmt(0, source, &UnstableFeatures::all(), &mut diagnostics_manager);

        if diagnostics_manager.has_errors() {
            return Err(simplicity_err_to_fmt_err(diagnostics_manager.diagnostics(), source));
        }

        parsed.ok_or_else(|| vec![FormattingError::from_error_kind(ErrorKind::ParseError, "Empty program")])
    }

    fn render(
        parsed: &Self::Parsed<'_>,
        source: &str,
        config: &InnerFmtConfig,
    ) -> Result<String, Vec<FormattingError>> {
        format_program(parsed, source, config).map_err(|error| vec![FormattingError::from_error_kind(error, source)])
    }
}

fn simplicity_err_to_fmt_err(simplicity_errs: &[Diagnostic], source: &str) -> Vec<FormattingError> {
    simplicity_errs
        .iter()
        .map(|diagnostic| FormattingError::from_simplicity_err(diagnostic, source))
        .collect()
}
