use simplicity::human_encoding::Token;

use super::token::{Comment, SyntaxToken};

#[derive(Debug)]
pub(crate) struct Program<'src> {
    pub(crate) definitions: Vec<Definition<'src>>,
    /// Comments after the last definition.
    pub(crate) end_comments: Vec<Comment<'src>>,
}

/// `name := expression : type`, where either the expression or the type can be missing.
#[derive(Debug)]
pub(crate) struct Definition<'src> {
    /// Comments on their own lines before the definition.
    pub(crate) comments: Vec<Comment<'src>>,
    pub(crate) blank_line_before: bool,
    pub(crate) name: SyntaxToken<'src>,
    pub(crate) value: Option<Value<'src>>,
    /// The colon and the type after it.
    pub(crate) ty: Option<TokenRun<'src>>,
    shape: Shape,
    shape_without_type: Shape,
}

/// `:= expression`
#[derive(Debug)]
pub(crate) struct Value<'src> {
    pub(crate) assign: SyntaxToken<'src>,
    pub(crate) expression: Expression<'src>,
}

#[derive(Debug)]
pub(crate) struct Expression<'src> {
    pub(crate) kind: ExpressionKind<'src>,
    shape: Shape,
}

#[derive(Debug)]
pub(crate) enum ExpressionKind<'src> {
    /// An expression without a layout of its own: `unit`, `const 0x00`, `?hole`, a name or a CMR.
    Atom(TokenRun<'src>),
    /// `(expression)` or `#{expression}`
    Group {
        open: SyntaxToken<'src>,
        inner: Box<Expression<'src>>,
        close: SyntaxToken<'src>,
    },
    /// `comp a b`
    Combinator {
        name: SyntaxToken<'src>,
        arguments: Vec<Expression<'src>>,
    },
}

/// Tokens that are only split across lines by comments. Never empty.
#[derive(Debug)]
pub(crate) struct TokenRun<'src> {
    pub(crate) tokens: Vec<SyntaxToken<'src>>,
    shape: Shape,
}

/// What a layout has to know about a node, computed once while parsing.
#[derive(Debug, Clone, Copy)]
struct Shape {
    flat_width: usize,
    must_break: bool,
    comment_before: bool,
    comment_after: bool,
}

impl<'src> Definition<'src> {
    pub(crate) fn new(mut name: SyntaxToken<'src>, value: Option<Value<'src>>, ty: Option<TokenRun<'src>>) -> Self {
        let comments = std::mem::take(&mut name.leading);

        let mut shape_without_type = Shape::of(&name);
        if let Some(value) = &value {
            shape_without_type = shape_without_type
                .then(1, Shape::of(&value.assign))
                .then(1, value.expression.shape);
        }
        let shape = match &ty {
            Some(ty) => shape_without_type.then(1, ty.shape),
            None => shape_without_type,
        };

        Self {
            comments,
            blank_line_before: name.blank_line_before,
            name,
            value,
            ty,
            shape,
            shape_without_type,
        }
    }

    /// Width on a single line, without comments.
    pub(crate) fn flat_width(&self) -> usize {
        self.shape.flat_width
    }

    /// Whether the author broke the expression, or a comment stands inside the definition.
    pub(crate) fn must_break(&self) -> bool {
        self.shape.must_break
    }

    /// [`Self::flat_width`] of the part before the type.
    pub(crate) fn flat_width_without_type(&self) -> usize {
        self.shape_without_type.flat_width
    }

    /// [`Self::must_break`] of the part before the type.
    pub(crate) fn must_break_without_type(&self) -> bool {
        self.shape_without_type.must_break
    }
}

impl<'src> Expression<'src> {
    pub(crate) fn atom(tokens: Vec<SyntaxToken<'src>>) -> Self {
        let run = TokenRun::new(tokens);

        Self {
            shape: run.shape,
            kind: ExpressionKind::Atom(run),
        }
    }

    pub(crate) fn group(open: SyntaxToken<'src>, inner: Self, close: SyntaxToken<'src>) -> Self {
        Self {
            shape: Shape::of(&open).then(0, inner.shape).then(0, Shape::of(&close)),
            kind: ExpressionKind::Group {
                open,
                inner: Box::new(inner),
                close,
            },
        }
    }

    pub(crate) fn combinator(name: SyntaxToken<'src>, arguments: Vec<Self>) -> Self {
        let mut shape = arguments
            .iter()
            .fold(Shape::of(&name), |shape, argument| shape.then(1, argument.shape));
        shape.must_break |= arguments.first().is_some_and(Self::starts_on_new_line);

        Self {
            kind: ExpressionKind::Combinator { name, arguments },
            shape,
        }
    }

    /// Width on a single line, without comments.
    pub(crate) fn flat_width(&self) -> usize {
        self.shape.flat_width
    }

    /// Whether the author broke a combinator in here, or a comment stands between two tokens.
    pub(crate) fn must_break(&self) -> bool {
        self.shape.must_break
    }

    /// Whether comments on their own lines stand before the first token.
    pub(crate) fn has_comment_before(&self) -> bool {
        self.shape.comment_before
    }

    fn starts_on_new_line(&self) -> bool {
        let first = match &self.kind {
            ExpressionKind::Atom(run) => &run.tokens[0],
            ExpressionKind::Group { open, .. } => open,
            ExpressionKind::Combinator { name, .. } => name,
        };

        first.newline_before
    }
}

impl<'src> TokenRun<'src> {
    pub(crate) fn new(tokens: Vec<SyntaxToken<'src>>) -> Self {
        let mut shape = Shape::of(&tokens[0]);
        for pair in tokens.windows(2) {
            let gap = usize::from(has_space_between(&pair[0].kind, &pair[1].kind));
            shape = shape.then(gap, Shape::of(&pair[1]));
        }

        Self { tokens, shape }
    }
}

impl Shape {
    fn of(token: &SyntaxToken<'_>) -> Self {
        Self {
            flat_width: token.text.len(),
            must_break: false,
            comment_before: !token.leading.is_empty(),
            comment_after: token.trailing.is_some(),
        }
    }

    /// The shape of `self` and `next` together, with `gap` columns between them.
    fn then(self, gap: usize, next: Self) -> Self {
        Self {
            flat_width: self.flat_width + gap + next.flat_width,
            must_break: self.must_break || next.must_break || self.comment_after || next.comment_before,
            comment_before: self.comment_before,
            comment_after: next.comment_after,
        }
    }
}

/// Whether a space separates two neighbouring tokens of a [`TokenRun`].
///
/// `?` stands before the name of a hole, and after the type that it makes optional.
pub(crate) fn has_space_between(left: &Token, right: &Token) -> bool {
    !matches!(
        (left, right),
        (Token::LParen, _)
            | (_, Token::RParen | Token::Question)
            | (Token::Question, Token::Symbol(_) | Token::Underscore)
    )
}
