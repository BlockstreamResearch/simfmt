use crate::simpl_fmt::syntax::{Definition, Expression};

use super::argument_per_line::ArgumentPerLine;
use super::broken_expression::BrokenExpression;
use super::layout::write_first;
use super::one_line::OneLine;
use super::type_on_own_line::TypeOnOwnLine;
use super::{Output, Space};

impl Definition<'_> {
    pub(crate) fn write(&self, space: Space, out: &mut Output) {
        write_first(&[&OneLine, &TypeOnOwnLine, &BrokenExpression], self, space, out);
    }
}

impl Expression<'_> {
    pub(crate) fn write(&self, space: Space, out: &mut Output) {
        write_first(&[&OneLine, &ArgumentPerLine], self, space, out);
    }
}
