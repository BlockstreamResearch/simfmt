use std::iter::Peekable;
use std::vec::IntoIter;

use simplicity::human_encoding::Token;

use super::error::{ParseError, ParseErrorKind};
use super::syntax::{Definition, Expression, Program, TokenRun, Value};
use super::token::{SyntaxToken, TokenizedSource, tokenize};

/// Parses the grammar of `simplicity::human_encoding`, keeping comments and parentheses.
///
/// Jet names, literal lengths and references are not checked: they don't matter for formatting.
pub(crate) fn parse(source: &str) -> Result<Program<'_>, ParseError> {
    let TokenizedSource { tokens, end_comments } = tokenize(source)?;
    let mut parser = Parser {
        tokens: tokens.into_iter().peekable(),
        end: source.len(),
    };

    let mut definitions = Vec::new();
    while parser.tokens.peek().is_some() {
        definitions.push(parser.definition()?);
    }

    Ok(Program {
        definitions,
        end_comments,
    })
}

struct Parser<'src> {
    tokens: Peekable<IntoIter<SyntaxToken<'src>>>,
    end: usize,
}

impl<'src> Parser<'src> {
    /// `name := expression`, `name := expression : type` or `name : type`
    fn definition(&mut self) -> Result<Definition<'src>, ParseError> {
        let name = self.expect("a name", is_name)?;

        let value = match self.eat(&Token::Assign) {
            Some(assign) => Some(Value {
                assign,
                expression: self.expression()?,
            }),
            None => None,
        };

        let ty = match self.eat(&Token::Colon) {
            Some(colon) => Some(self.arrow(colon)?),
            None if value.is_none() => return Err(self.unexpected("`:=` or `:`")),
            None => None,
        };

        Ok(Definition::new(name, value, ty))
    }

    fn expression(&mut self) -> Result<Expression<'src>, ParseError> {
        const EXPECTED: &str = "an expression";

        let first = self.next(EXPECTED)?;

        Ok(match first.kind {
            Token::Unit | Token::Iden | Token::Witness | Token::Jet(_) | Token::Symbol(_) | Token::Underscore => {
                Expression::atom(vec![first])
            }
            Token::Question => {
                let name = self.expect("a name", is_name)?;
                Expression::atom(vec![first, name])
            }
            Token::Const | Token::Fail => {
                let literal = self.expect("a literal", is_literal)?;
                Expression::atom(vec![first, literal])
            }
            Token::LParen => {
                let inner = self.expression()?;
                let close = self.expect("`)`", |token| *token == Token::RParen)?;
                Expression::group(first, inner, close)
            }
            Token::InjL | Token::InjR | Token::Take | Token::Drop => {
                let argument = self.expression()?;
                Expression::combinator(first, vec![argument])
            }
            Token::Case | Token::Comp | Token::Pair | Token::Disconnect => {
                let left = self.expression()?;
                let right = self.expression()?;
                Expression::combinator(first, vec![left, right])
            }
            Token::AssertL => {
                let left = self.expression()?;
                let right = self.cmr()?;
                Expression::combinator(first, vec![left, right])
            }
            Token::AssertR => {
                let left = self.cmr()?;
                let right = self.expression()?;
                Expression::combinator(first, vec![left, right])
            }
            _ => return Err(unexpected_token(EXPECTED, &first)),
        })
    }

    /// `#{expression}` or a CMR literal
    fn cmr(&mut self) -> Result<Expression<'src>, ParseError> {
        let first = self.expect("a CMR", |token| {
            matches!(token, Token::HashBrace | Token::CmrLiteral(_))
        })?;
        if first.kind != Token::HashBrace {
            return Ok(Expression::atom(vec![first]));
        }

        let inner = self.expression()?;
        let close = self.expect("`}`", |token| *token == Token::RBrace)?;

        Ok(Expression::group(first, inner, close))
    }

    /// `type -> type`, after its colon
    fn arrow(&mut self, colon: SyntaxToken<'src>) -> Result<TokenRun<'src>, ParseError> {
        let mut tokens = vec![colon];

        self.ty(&mut tokens)?;
        tokens.push(self.expect("`->`", |token| *token == Token::Arrow)?);
        self.ty(&mut tokens)?;

        Ok(TokenRun::new(tokens))
    }

    fn ty(&mut self, tokens: &mut Vec<SyntaxToken<'src>>) -> Result<(), ParseError> {
        loop {
            let first = self.expect("a type", |token| {
                is_name(token) || matches!(token, Token::One | Token::Two | Token::TwoExp(_) | Token::LParen)
            })?;
            let is_group = first.kind == Token::LParen;
            tokens.push(first);
            if is_group {
                self.ty(tokens)?;
                tokens.push(self.expect("`)`", |token| *token == Token::RParen)?);
            }

            while let Some(question) = self.eat(&Token::Question) {
                tokens.push(question);
            }

            match self.eat(&Token::Plus).or_else(|| self.eat(&Token::Star)) {
                Some(operator) => tokens.push(operator),
                None => return Ok(()),
            }
        }
    }

    fn next(&mut self, expected: &'static str) -> Result<SyntaxToken<'src>, ParseError> {
        match self.tokens.next() {
            Some(token) => Ok(token),
            None => Err(self.unexpected(expected)),
        }
    }

    fn eat(&mut self, kind: &Token) -> Option<SyntaxToken<'src>> {
        self.tokens.next_if(|token| token.kind == *kind)
    }

    fn expect(
        &mut self,
        expected: &'static str,
        accepts: impl Fn(&Token) -> bool,
    ) -> Result<SyntaxToken<'src>, ParseError> {
        match self.tokens.next_if(|token| accepts(&token.kind)) {
            Some(token) => Ok(token),
            None => Err(self.unexpected(expected)),
        }
    }

    /// The error for the next token, which is not `expected`.
    fn unexpected(&mut self, expected: &'static str) -> ParseError {
        match self.tokens.peek() {
            Some(token) => unexpected_token(expected, token),
            None => ParseError {
                kind: ParseErrorKind::EndOfFile { expected },
                span: self.end..self.end,
            },
        }
    }
}

fn unexpected_token(expected: &'static str, token: &SyntaxToken<'_>) -> ParseError {
    ParseError {
        kind: ParseErrorKind::WrongToken {
            expected,
            found: token.text.to_owned(),
        },
        span: token.span.clone(),
    }
}

fn is_name(token: &Token) -> bool {
    matches!(token, Token::Symbol(_) | Token::Underscore)
}

fn is_literal(token: &Token) -> bool {
    matches!(token, Token::Underscore | Token::BinLiteral(_) | Token::HexLiteral(_))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Checks the message of the error in `source`, and the text that it points at.
    fn assert_error(source: &str, message: &str, at: &str) {
        let error = parse(source).unwrap_err();

        assert_eq!(error.to_string(), message, "in {source:?}");
        assert_eq!(&source[error.span], at, "in {source:?}");
    }

    #[test]
    fn parses_every_kind_of_expression() {
        let cmr = "#".to_owned() + &"ab".repeat(32);
        let expressions = [
            "unit",
            "iden",
            "witness",
            "jet_verify",
            "name",
            "_",
            "?hole",
            "const 0x00",
            "const 0b1",
            "const _",
            "fail 0x00",
            "((unit))",
            "injl unit",
            "injr unit",
            "take unit",
            "drop unit",
            "case unit unit",
            "comp unit unit",
            "pair unit unit",
            "disconnect unit ?hole",
            "assertl unit #{unit}",
            "assertr #{comp unit unit} unit",
            &format!("assertl unit {cmr}"),
        ];

        for expression in expressions {
            for source in [
                format!("a := {expression}"),
                format!("a := {expression} : 1 -> 1 b := unit"),
            ] {
                assert!(parse(&source).is_ok(), "{source:?}: {:?}", parse(&source));
            }
        }
    }

    #[test]
    fn parses_types() {
        for ty in ["1", "2", "2^256", "A", "_", "2??", "1 + 2 * A", "(1 + 2)? * (2^8)"] {
            let source = format!("a : {ty} -> {ty}");
            assert!(parse(&source).is_ok(), "{source:?}: {:?}", parse(&source));
        }
    }

    #[test]
    fn rejects_unexpected_characters() {
        assert_error("a := unit;", "unexpected character `;`", ";");
    }

    #[test]
    fn rejects_bad_definitions() {
        assert_error("unit := unit", "expected a name, found `unit`", "unit");
        assert_error("a unit", "expected `:=` or `:`, found `unit`", "unit");
        assert_error("a", "expected `:=` or `:`, found the end of the file", "");
    }

    #[test]
    fn rejects_bad_expressions() {
        assert_error("a := )", "expected an expression, found `)`", ")");
        assert_error(
            "a := comp unit",
            "expected an expression, found the end of the file",
            "",
        );
        assert_error("a := (unit", "expected `)`, found the end of the file", "");
        assert_error("a := (unit unit)", "expected `)`, found `unit`", "unit");
        assert_error("a := ?unit", "expected a name, found `unit`", "unit");
        assert_error("a := const unit", "expected a literal, found `unit`", "unit");
        assert_error("a := fail b", "expected a literal, found `b`", "b");
    }

    #[test]
    fn rejects_bad_cmrs() {
        assert_error("a := assertl unit b", "expected a CMR, found `b`", "b");
        assert_error("a := assertr unit b", "expected a CMR, found `unit`", "unit");
        assert_error("a := assertl unit #{unit)", "expected `}`, found `)`", ")");
    }

    #[test]
    fn rejects_bad_types() {
        assert_error("a : -> 1", "expected a type, found `->`", "->");
        assert_error("a : 1 + -> 1", "expected a type, found `->`", "->");
        assert_error("a : (1 -> 1", "expected `)`, found `->`", "->");
        assert_error("a : 1", "expected `->`, found the end of the file", "");
        assert_error("a := unit : 1 1", "expected `->`, found `1`", "1");
    }
}
