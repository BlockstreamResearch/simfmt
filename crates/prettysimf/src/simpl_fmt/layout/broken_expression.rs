use crate::simpl_fmt::syntax::Definition;

use super::layout::Layout;
use super::{Output, Space};

/// The expression over several lines, then the type on its own line.
///
/// ```text
/// increment128 := pair (comp high128 (take iden)) (pair (comp high128 (drop iden)) (comp low128 (drop iden))) : (2 * 2^128) -> (2 * 2^128)
/// ```
/// becomes
/// ```text
/// increment128 := pair
///     (comp high128 (take iden))
///     (pair (comp high128 (drop iden)) (comp low128 (drop iden)))
///     : (2 * 2^128) -> (2 * 2^128)
/// ```
#[derive(Debug)]
pub(crate) struct BrokenExpression;

impl Layout<Definition<'_>> for BrokenExpression {
    fn accepts(&self, _definition: &Definition<'_>, _space: Space) -> bool {
        true
    }

    fn write(&self, definition: &Definition<'_>, space: Space, out: &mut Output) {
        let name = &definition.name;
        out.token(name, space);

        if let Some(value) = &definition.value {
            out.space();
            out.token(&value.assign, space.nested());

            if value.assign.trailing.is_some() || value.expression.has_comment_before() {
                out.newline(space.nested().indent);
                value.expression.write(space.nested(), out);
            } else {
                let head_width = name.text.len() + 1 + value.assign.text.len() + 1;
                out.space();
                value.expression.write(space.after(head_width), out);
            }
        }
        if let Some(ty) = &definition.ty {
            out.newline(space.nested().indent);
            ty.write(space, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::simpl_fmt::test_utils::assert_format;

    #[test]
    fn a_long_expression_breaks_at_the_outermost_combinator() {
        assert_format(
            100,
            "increment128 := pair (comp high128 (take iden)) (pair (comp high128 (drop iden)) (comp low128 (drop iden))) : (2 * 2^128) -> (2 * 2^128)",
            "increment128 := pair
    (comp high128 (take iden))
    (pair (comp high128 (drop iden)) (comp low128 (drop iden)))
    : (2 * 2^128) -> (2 * 2^128)
",
        );
    }

    #[test]
    fn breaks_of_the_author_stay() {
        let source = "sha256 := comp
    comp
        pair sha256_init iden
        jet_sha_256_ctx_8_add_32
    jet_sha_256_ctx_8_finalize
";
        assert_format(100, source, source);
    }

    #[test]
    fn a_name_that_is_too_long_stays() {
        assert_format(5, "a := long_name : 1 -> 1", "a := long_name\n    : 1 -> 1\n");
    }

    #[test]
    fn comments_before_the_expression_are_kept() {
        assert_format(
            100,
            "a -- name\n:= -- assign\n-- expression\ncomp\nunit iden",
            "a -- name\n    := -- assign\n    -- expression\n    comp\n        unit\n        iden\n",
        );
    }
}
