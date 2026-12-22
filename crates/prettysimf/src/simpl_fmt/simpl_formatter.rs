use crate::config::InnerFmtConfig;
use crate::fmt_processor::{FormattingError, LangFormatter};

use super::parser::parse;
use super::program::format_program;
use super::syntax::Program;

/// Formats Simplicity (`.simpl`).
pub(crate) struct SimplFormatter;

impl LangFormatter for SimplFormatter {
    type Parsed<'src> = Program<'src>;

    fn parse(source: &str) -> Result<Self::Parsed<'_>, Vec<FormattingError>> {
        parse(source).map_err(|error| {
            let message = error.to_string();
            vec![FormattingError::from_parse_error(message, error.span, source)]
        })
    }

    fn render(
        parsed: &Self::Parsed<'_>,
        _source: &str,
        config: &InnerFmtConfig,
    ) -> Result<String, Vec<FormattingError>> {
        Ok(format_program(parsed, config))
    }
}

#[cfg(test)]
mod tests {
    use crate::simpl_fmt::test_utils::format;
    use crate::simpl_fmt::token::{Comment, SyntaxToken, TokenizedSource, tokenize};

    const LINE_WIDTHS: [usize; 3] = [1, 30, 100];

    /// Every construct of the grammar.
    const SOURCE: &str = "a := comp (pair ?hole const 0x00) (assertl (take iden) #{ unit }) : (1 + 2?) * 2^8 -> _ \
                          b : 1 -> 1 \
                          c := assertr #{ (fail 0b1) } case jet_verify a";

    /// Tokens, and comments with the side of the token that they stand on.
    fn content(source: &str) -> Vec<String> {
        fn text(comment: &Comment<'_>) -> String {
            comment.text.to_owned()
        }
        fn token_content(token: &SyntaxToken<'_>) -> Vec<String> {
            let mut content: Vec<_> = token.leading.iter().map(text).collect();
            content.push(token.text.to_owned());
            content.extend(
                token
                    .trailing
                    .iter()
                    .map(|comment| format!("trailing {}", comment.text)),
            );
            content
        }

        let TokenizedSource { tokens, end_comments } = tokenize(source).unwrap();

        tokens
            .iter()
            .flat_map(token_content)
            .chain(end_comments.iter().map(text))
            .collect()
    }

    fn assert_kept_and_stable(source: &str) {
        for line_width in LINE_WIDTHS {
            let formatted = format(line_width, source);

            assert_eq!(content(&formatted), content(source), "in {source:?}\n{formatted}");
            assert_eq!(format(line_width, &formatted), formatted, "in {source:?}");
        }
    }

    /// Puts line breaks and comments into every pair of gaps between tokens.
    #[test]
    fn tokens_and_comments_are_kept_and_a_second_run_changes_nothing() {
        const TRIVIA: [&str; 5] = [
            "\n",
            "\n\n\n",
            " -- trailing\n",
            "\n-- own line\n",
            " -- both\n\n-- kinds\n",
        ];

        let tokens = tokenize(SOURCE).unwrap().tokens;
        let build = |trivia_at: &dyn Fn(usize) -> &'static str| {
            let mut source = trivia_at(0).to_owned();
            for (index, token) in tokens.iter().enumerate() {
                source.push_str(token.text);
                source.push_str(trivia_at(index + 1));
            }
            source
        };

        for first in 0..=tokens.len() {
            for second in first..=tokens.len() {
                for (index, first_trivia) in TRIVIA.into_iter().enumerate() {
                    let second_trivia = TRIVIA[(index + second) % TRIVIA.len()];

                    assert_kept_and_stable(&build(&|gap| match gap {
                        gap if gap == first => first_trivia,
                        gap if gap == second => second_trivia,
                        _ => " ",
                    }));
                }
            }
        }

        for trivia in TRIVIA {
            assert_kept_and_stable(&build(&|_| trivia));
        }
    }
}
