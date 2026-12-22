use std::sync::Arc;

use tracing::debug;

use crate::config::{FmtConfig, NewlineStyle};
use crate::error::ErrorKind;
use crate::fmt_processor::{FormatHandler, FormattingError};
use crate::newline_style::apply_newline_style;
use crate::reporter::FormatReport;
use crate::utils::{FileName, FormatInput};

pub(crate) struct FormatContext<'a, T: FormatHandler> {
    pub(crate) report: FormatReport,
    fmt_config: &'a FmtConfig,
    handler: &'a mut T,
}

pub(crate) struct RawFormatContext {
    file: FileName,
    input_text: Arc<str>,
}

impl RawFormatContext {
    pub(crate) fn new(input: FormatInput) -> Result<Self, ErrorKind> {
        let main_file = input.file_name();
        let input_text = Arc::from(input.load()?);

        Ok(RawFormatContext {
            file: main_file,
            input_text,
        })
    }

    pub(crate) fn input_text(&self) -> &str {
        &self.input_text
    }
}

impl<'a, T: FormatHandler + 'a> FormatContext<'a, T> {
    pub(crate) fn new(report: FormatReport, config: &'a FmtConfig, handler: &'a mut T) -> Self {
        FormatContext {
            report,
            fmt_config: config,
            handler,
        }
    }

    pub(crate) fn finish_file(
        &mut self,
        raw_ctx: RawFormatContext,
        formatted: Result<String, Vec<FormattingError>>,
    ) -> Result<(), ErrorKind> {
        let mut formatted = match formatted {
            Ok(formatted) => formatted,
            Err(errors) => {
                debug!(file = %raw_ctx.file, errors = errors.len(), "formatting failed");
                let has_parsing_errors = errors.iter().any(|error| matches!(&error.kind, ErrorKind::ParseError));
                self.report.append(raw_ctx.file, errors);
                if has_parsing_errors {
                    self.report.add_parsing_error();
                }
                return Ok(());
            }
        };

        debug!(file = %raw_ctx.file, newline_style = %self.fmt_config.newline_style(), "applying newline style");

        ensure_single_trailing_newline(
            self.fmt_config.newline_style(),
            &mut formatted,
            raw_ctx.input_text.as_ref(),
        );

        apply_newline_style(
            self.fmt_config.newline_style(),
            &mut formatted,
            raw_ctx.input_text.as_ref(),
        );

        self.handler
            .handle_formatted_file(raw_ctx.file, raw_ctx.input_text, formatted, &mut self.report)
    }
}

fn ensure_single_trailing_newline(newline_style: NewlineStyle, formatted_text: &mut String, raw_input_text: &str) {
    if formatted_text.is_empty() {
        return;
    }

    let content_len = formatted_text.trim_end_matches(['\r', '\n']).len();
    formatted_text.truncate(content_len);
    formatted_text.push('\n');
    apply_newline_style(newline_style, formatted_text, raw_input_text);
}

#[cfg(test)]
mod tests {
    use crate::fmt_processor::LangFormatter;
    use crate::reporter::FormatReportFormatterBuilder;
    use crate::simf_fmt::SimfFormatter;

    use super::*;

    #[test]
    fn ensures_exactly_one_trailing_newline() {
        let mut formatted = String::from("fn main() {}\n\n\n");
        ensure_single_trailing_newline(NewlineStyle::Unix, &mut formatted, "");

        assert_eq!(formatted, "fn main() {}\n");
    }

    #[test]
    fn uses_the_auto_detected_newline_style() {
        let mut formatted = String::from("fn main() {}");
        ensure_single_trailing_newline(NewlineStyle::Auto, &mut formatted, "fn main() {}\r\n");

        assert_eq!(formatted, "fn main() {}\r\n");
    }

    #[test]
    fn leaves_empty_formatted_text_empty() {
        let mut formatted = String::new();
        ensure_single_trailing_newline(NewlineStyle::Unix, &mut formatted, "");

        assert_eq!(formatted, "");
    }

    #[test]
    fn parser_errors_are_rendered_with_source_context() {
        let source = "// before one\n// before two\nfn main() {\n    match true {\n        false => () true => (),\n    }\n}\n// after one\n// after two\n";
        let Err(errors) = SimfFormatter::parse(source) else {
            panic!("missing match-arm comma must not parse");
        };
        let mut report = FormatReport::new();
        report.append(FileName::Stdin, errors);
        report.add_parsing_error();

        let rendered = FormatReportFormatterBuilder::new(&report).build().to_string();

        assert!(rendered.contains("error: Grammar error: Missing ',' after a match arm"));
        assert!(rendered.contains("--> <stdin>:5:"), "{rendered}");
        assert!(rendered.contains("false => () true =>"));
        assert!(rendered.contains('^'));
        assert!(!rendered.contains("// before one"), "{rendered}");
        assert!(!rendered.contains("// after one"), "{rendered}");
    }

    #[test]
    fn lost_comments_are_rendered_as_user_errors() {
        let source = "// missed comment\nfn main() {}\n";
        let report = FormatReport::new();
        report.append(
            FileName::Stdin,
            vec![FormattingError::from_error_kind(
                ErrorKind::LostComment {
                    line: 1,
                    start: 0,
                    end: 17,
                },
                source,
            )],
        );

        let rendered = FormatReportFormatterBuilder::new(&report).build().to_string();

        assert!(rendered.contains("error: cannot format comment on line 1 at byte span 0..17"));
        assert!(rendered.contains("--> <stdin>:1:1"));
        assert!(rendered.contains("// missed comment"));
        assert!(!rendered.contains("internal"));
        assert!(report.internal.borrow().1.has_unformatted_code_errors);
    }
}
