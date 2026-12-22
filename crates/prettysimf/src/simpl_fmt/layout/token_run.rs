use crate::simpl_fmt::syntax::{TokenRun, has_space_between};

use super::{Output, Space};

impl TokenRun<'_> {
    /// Writes the tokens on one line. After a comment they continue one level deeper.
    pub(crate) fn write(&self, space: Space, out: &mut Output) {
        let mut previous = None;

        for token in &self.tokens {
            if previous.is_some_and(|previous| has_space_between(previous, &token.kind)) {
                out.space();
            }
            out.token(token, space.nested());
            previous = Some(&token.kind);
        }
    }
}
