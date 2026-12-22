use crate::simpl_fmt::syntax::{Expression, ExpressionKind};

use super::layout::Layout;
use super::{Output, Space};

/// The combinator on the first line, then every argument on its own indented line.
///
/// ```text
/// pair (comp high128 (drop iden)) (comp low128 (drop iden))
/// ```
/// becomes
/// ```text
/// pair
///     (comp high128 (drop iden))
///     (comp low128 (drop iden))
/// ```
#[derive(Debug)]
pub(crate) struct ArgumentPerLine;

impl Layout<Expression<'_>> for ArgumentPerLine {
    fn accepts(&self, _expression: &Expression<'_>, _space: Space) -> bool {
        true
    }

    fn write(&self, expression: &Expression<'_>, space: Space, out: &mut Output) {
        match &expression.kind {
            ExpressionKind::Atom(run) => run.write(space, out),
            ExpressionKind::Group { open, inner, close } => {
                out.token(open, space);

                let close_width = close.text.len();
                if open.trailing.is_some() || inner.has_comment_before() {
                    out.newline(space.nested().indent);
                    inner.write(space.nested().reserve(close_width), out);
                } else {
                    inner.write(space.after(open.text.len()).reserve(close_width), out);
                }

                out.token(close, space);
            }
            ExpressionKind::Combinator { name, arguments } => {
                out.token(name, space);

                for (index, argument) in arguments.iter().enumerate() {
                    let is_last = index + 1 == arguments.len();
                    let line = if is_last {
                        space.nested()
                    } else {
                        space.nested().unreserved()
                    };

                    out.newline(line.indent);
                    argument.write(line, out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::simpl_fmt::test_utils::assert_format;

    #[test]
    fn long_arguments_break_the_same_way() {
        assert_format(
            30,
            "a := pair (comp high128 (drop iden)) (pair (comp high128 (drop iden)) (comp low128 (drop iden)))",
            "a := pair
    (comp high128 (drop iden))
    (pair
        (comp
            high128
            (drop iden))
        (comp
            low128
            (drop iden)))
",
        );
    }

    #[test]
    fn closing_parentheses_have_to_fit() {
        assert_format(
            20,
            "a := take (((comp abc def)))",
            "a := take\n    (((comp\n        abc\n        def)))\n",
        );
        assert_format(
            21,
            "a := take (((comp abc def)))",
            "a := take\n    (((comp\n        abc\n        def)))\n",
        );
        assert_format(
            22,
            "a := take (((comp abc def)))",
            "a := take\n    (((comp abc def)))\n",
        );
    }

    #[test]
    fn assertions_break_like_other_combinators() {
        assert_format(
            20,
            "a := assertl (take iden) #{comp unit iden}",
            "a := assertl\n    (take iden)\n    #{comp\n        unit\n        iden}\n",
        );
    }

    #[test]
    fn only_a_break_before_the_first_argument_counts() {
        assert_format(100, "a := comp\n(pair b\nc) d", "a := comp\n    (pair b c)\n    d\n");
        assert_format(
            100,
            "a := comp (pair\nb c) d",
            "a := comp\n    (pair\n        b\n        c)\n    d\n",
        );
    }

    #[test]
    fn comments_break_the_combinators_around_them() {
        assert_format(
            100,
            "a := comp (pair b -- b\n c) -- pair\n-- d\nd -- end",
            "a := comp\n    (pair\n        b -- b\n        c) -- pair\n    -- d\n    d -- end\n",
        );
        assert_format(100, "a := comp -- comp\nb c", "a := comp -- comp\n    b\n    c\n");
    }

    #[test]
    fn comments_inside_parentheses_are_kept() {
        assert_format(
            100,
            "a := ( -- open\nunit -- unit\n-- close\n)",
            "a := ( -- open\n    unit -- unit\n-- close\n)\n",
        );
        assert_format(100, "a := const -- const\n0x00", "a := const -- const\n    0x00\n");
    }
}
