use crate::simpl_fmt::syntax::{Definition, Expression, ExpressionKind};

use super::layout::Layout;
use super::{Output, Space};

/// Everything on one line, with one space between tokens and none inside parentheses.
///
/// ```text
/// pr1:=pair const1   ( sig1 ):1->(2^512*2^512)
/// ```
/// becomes
/// ```text
/// pr1 := pair const1 (sig1) : 1 -> (2^512 * 2^512)
/// ```
#[derive(Debug)]
pub(crate) struct OneLine;

impl Layout<Definition<'_>> for OneLine {
    fn accepts(&self, definition: &Definition<'_>, space: Space) -> bool {
        !definition.must_break() && space.fits(definition.flat_width())
    }

    fn write(&self, definition: &Definition<'_>, space: Space, out: &mut Output) {
        out.token(&definition.name, space);
        if let Some(value) = &definition.value {
            out.space();
            out.token(&value.assign, space);
            out.space();
            write_flat(&value.expression, space, out);
        }
        if let Some(ty) = &definition.ty {
            out.space();
            ty.write(space, out);
        }
    }
}

impl Layout<Expression<'_>> for OneLine {
    fn accepts(&self, expression: &Expression<'_>, space: Space) -> bool {
        !expression.must_break() && space.fits(expression.flat_width())
    }

    fn write(&self, expression: &Expression<'_>, space: Space, out: &mut Output) {
        write_flat(expression, space, out);
    }
}

pub(crate) fn write_flat(expression: &Expression<'_>, space: Space, out: &mut Output) {
    match &expression.kind {
        ExpressionKind::Atom(run) => run.write(space, out),
        ExpressionKind::Group { open, inner, close } => {
            out.token(open, space);
            write_flat(inner, space, out);
            out.token(close, space);
        }
        ExpressionKind::Combinator { name, arguments } => {
            out.token(name, space);
            for argument in arguments {
                out.space();
                write_flat(argument, space, out);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::simpl_fmt::test_utils::assert_format;

    #[test]
    fn spaces_are_normalized() {
        assert_format(
            100,
            "pr1:=pair const1   ( sig1 ):1->(2^512*2^512)--31ae2960",
            "pr1 := pair const1 (sig1) : 1 -> (2^512 * 2^512) --31ae2960\n",
        );
        assert_format(
            100,
            "a := assertl ( ? hole ) #{ const  0x00 } : ( 2 ? ) ? + A ->_",
            "a := assertl (?hole) #{const 0x00} : (2?)? + A -> _\n",
        );
    }

    #[test]
    fn breaks_outside_combinators_are_joined() {
        assert_format(100, "a\n:=\n(\nunit\n)\n:\n1\n->\n1", "a := (unit) : 1 -> 1\n");
        assert_format(100, "a := comp unit\n  iden", "a := comp unit iden\n");
    }

    #[test]
    fn a_line_of_exactly_the_line_width_fits() {
        let line = "a := comp unit iden : 1 -> 1\n";
        assert_format(line.len() - 1, line, line);
    }

    #[test]
    fn a_trailing_comment_does_not_count() {
        let line = "a := comp unit iden -- a long comment\n";
        assert_format(20, line, line);
    }
}
