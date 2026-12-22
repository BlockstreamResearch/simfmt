use std::ops::Range;

use simplicity::human_encoding::{FmtToken, Token, TriviaToken};
use simplicity::logos::Logos;

use super::error::{ParseError, ParseErrorKind};

/// A comment, without the whitespace at its end.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Comment<'src> {
    pub(crate) text: &'src str,
    pub(crate) blank_line_before: bool,
}

/// A token together with the comments around it.
///
/// Every comment belongs to exactly one token, so writing all tokens writes all comments.
#[derive(Debug, PartialEq)]
pub(crate) struct SyntaxToken<'src> {
    pub(crate) kind: Token,
    pub(crate) text: &'src str,
    pub(crate) span: Range<usize>,
    /// Comments on their own lines before the token.
    pub(crate) leading: Vec<Comment<'src>>,
    /// The comment after the token, on the same line.
    pub(crate) trailing: Option<Comment<'src>>,
    pub(crate) newline_before: bool,
    pub(crate) blank_line_before: bool,
}

#[derive(Debug)]
pub(crate) struct TokenizedSource<'src> {
    pub(crate) tokens: Vec<SyntaxToken<'src>>,
    /// Comments on their own lines after the last token.
    pub(crate) end_comments: Vec<Comment<'src>>,
}

pub(crate) fn tokenize(source: &str) -> Result<TokenizedSource<'_>, ParseError> {
    let mut tokens: Vec<SyntaxToken<'_>> = Vec::new();
    let mut comments = Vec::new();
    // Line breaks since the last token or comment.
    let mut newlines = 0;

    for (token, span) in FmtToken::lexer(source).spanned() {
        let text = &source[span.clone()];

        match token {
            Ok(FmtToken::Trivia(TriviaToken::Whitespace)) => {}
            Ok(FmtToken::Trivia(TriviaToken::Newline)) => newlines += 1,
            Ok(FmtToken::Trivia(TriviaToken::LineComment)) => {
                let comment = Comment {
                    text: text.trim_end_matches([' ', '\t', '\r']),
                    blank_line_before: newlines > 1,
                };

                match tokens.last_mut() {
                    Some(token) if newlines == 0 => token.trailing = Some(comment),
                    _ => comments.push(comment),
                }
                newlines = 0;
            }
            Ok(FmtToken::Token(kind)) => {
                tokens.push(SyntaxToken {
                    kind,
                    text,
                    span,
                    leading: std::mem::take(&mut comments),
                    trailing: None,
                    newline_before: newlines > 0,
                    blank_line_before: newlines > 1,
                });
                newlines = 0;
            }
            Err(()) => {
                return Err(ParseError {
                    kind: ParseErrorKind::BadCharacter(text.to_owned()),
                    span,
                });
            }
        }
    }

    Ok(TokenizedSource {
        tokens,
        end_comments: comments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts<'src>(comments: &[Comment<'src>]) -> Vec<&'src str> {
        comments.iter().map(|comment| comment.text).collect()
    }

    #[test]
    fn comments_belong_to_the_neighbouring_token() {
        let source = "-- first\n\n-- second\na := unit -- trailing  \r\n-- own line\n-- end\n";

        let TokenizedSource { tokens, end_comments } = tokenize(source).unwrap();

        assert_eq!(texts(&tokens[0].leading), ["-- first", "-- second"]);
        assert!(!tokens[0].leading[0].blank_line_before);
        assert!(tokens[0].leading[1].blank_line_before);

        assert_eq!(tokens[2].text, "unit");
        assert_eq!(tokens[2].trailing.as_ref().unwrap().text, "-- trailing");

        assert_eq!(texts(&end_comments), ["-- own line", "-- end"]);
    }

    #[test]
    fn line_breaks_are_recorded() {
        let tokens = tokenize("a\nb\r\n\r\nc d").unwrap().tokens;
        let breaks = tokens
            .iter()
            .map(|token| (token.newline_before, token.blank_line_before))
            .collect::<Vec<_>>();

        assert_eq!(breaks, [(false, false), (true, false), (true, true), (false, false)]);
    }

    #[test]
    fn unexpected_character_has_a_span() {
        assert_eq!(
            tokenize("a := é").unwrap_err(),
            ParseError {
                kind: ParseErrorKind::BadCharacter("é".to_owned()),
                span: 5..7,
            }
        );
    }
}
