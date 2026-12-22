use crate::simpl_fmt::token::{Comment, SyntaxToken};

use super::Space;

/// The formatted text. Writes tokens together with their comments.
#[derive(Debug, Default)]
pub(crate) struct Output {
    text: String,
    gap: Gap,
    ends_with_comment: bool,
}

/// What separates the next token from the text before it.
#[derive(Debug, Clone, Copy, Default)]
enum Gap {
    #[default]
    None,
    Space,
    Newline {
        indent: usize,
    },
}

impl Output {
    pub(crate) fn space(&mut self) {
        self.gap = Gap::Space;
    }

    pub(crate) fn newline(&mut self, indent: usize) {
        self.gap = Gap::Newline { indent };
    }

    pub(crate) fn blank_line(&mut self) {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
    }

    /// Writes `token` and its comments. If a comment needs a line break before the token, the new
    /// line is indented like `space`.
    pub(crate) fn token(&mut self, token: &SyntaxToken<'_>, space: Space) {
        let needs_newline = self.ends_with_comment || !token.leading.is_empty();

        match self.gap {
            Gap::Newline { indent } => self.start_token_line(token, indent),
            _ if needs_newline => self.start_token_line(token, space.indent),
            Gap::Space => self.text.push(' '),
            Gap::None => {}
        }
        self.gap = Gap::None;

        self.text.push_str(token.text);
        if let Some(comment) = &token.trailing {
            self.text.push(' ');
            self.text.push_str(comment.text);
        }
        self.ends_with_comment = token.trailing.is_some();
    }

    pub(crate) fn comment_line(&mut self, comment: &Comment<'_>, indent: usize) {
        self.start_line(indent);
        self.text.push_str(comment.text);
        self.ends_with_comment = true;
    }

    pub(crate) fn finish(mut self) -> String {
        if !self.text.is_empty() {
            self.text.push('\n');
        }

        self.text
    }

    fn start_token_line(&mut self, token: &SyntaxToken<'_>, indent: usize) {
        for comment in &token.leading {
            self.comment_line(comment, indent);
        }
        self.start_line(indent);
    }

    fn start_line(&mut self, indent: usize) {
        if !self.text.is_empty() {
            self.text.push('\n');
        }
        self.text.extend(std::iter::repeat_n(' ', indent));
    }
}
