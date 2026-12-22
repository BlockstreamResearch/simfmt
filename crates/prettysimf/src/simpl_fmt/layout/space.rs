use crate::config::InnerFmtConfig;

/// The room that is left for a node.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Space {
    /// Indentation of the current line.
    pub(crate) indent: usize,
    /// Columns left on the current line.
    width: usize,
    /// Columns needed right after the node, for closing parentheses.
    reserved: usize,
    indent_width: usize,
    line_width: usize,
}

impl Space {
    /// An empty line without indentation.
    pub(crate) fn new(config: &InnerFmtConfig) -> Self {
        Self {
            indent: 0,
            width: config.line_width,
            reserved: 0,
            indent_width: config.indent_width,
            line_width: config.line_width,
        }
    }

    pub(crate) fn fits(self, width: usize) -> bool {
        width + self.reserved <= self.width
    }

    /// A new line, one level deeper.
    pub(crate) fn nested(self) -> Self {
        let indent = self.indent + self.indent_width;

        Self {
            indent,
            width: self.line_width.saturating_sub(indent),
            ..self
        }
    }

    /// The rest of the line after `columns`.
    pub(crate) fn after(self, columns: usize) -> Self {
        Self {
            width: self.width.saturating_sub(columns),
            ..self
        }
    }

    /// Keeps `columns` more free after the node.
    pub(crate) fn reserve(self, columns: usize) -> Self {
        Self {
            reserved: self.reserved + columns,
            ..self
        }
    }

    /// For a node with a line break after it.
    pub(crate) fn unreserved(self) -> Self {
        Self { reserved: 0, ..self }
    }
}
