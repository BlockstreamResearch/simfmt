use crate::simpl_fmt::syntax::Definition;

use super::layout::Layout;
use super::one_line::write_flat;
use super::{Output, Space};

/// The type on its own indented line.
///
/// ```text
/// export := comp (pair first_bit iden) (case (drop injl iden) (drop injr last32)) : 2^256 -> (2^256 + 2^32)
/// ```
/// becomes
/// ```text
/// export := comp (pair first_bit iden) (case (drop injl iden) (drop injr last32))
///     : 2^256 -> (2^256 + 2^32)
/// ```
#[derive(Debug)]
pub(crate) struct TypeOnOwnLine;

impl Layout<Definition<'_>> for TypeOnOwnLine {
    fn accepts(&self, definition: &Definition<'_>, space: Space) -> bool {
        definition.ty.is_some()
            && !definition.must_break_without_type()
            && space.fits(definition.flat_width_without_type())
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
            out.newline(space.nested().indent);
            ty.write(space, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::simpl_fmt::test_utils::assert_format;

    #[test]
    fn a_long_definition_moves_its_type() {
        assert_format(
            100,
            "export := comp (pair first_bit iden) (case (drop injl iden) (drop injr last32)) : 2^256 -> (2^256 + 2^32)",
            "export := comp (pair first_bit iden) (case (drop injl iden) (drop injr last32))\n    : 2^256 -> (2^256 + 2^32)\n",
        );
    }

    #[test]
    fn a_long_declaration_moves_its_type() {
        assert_format(20, "function : 2^256 -> 2^256", "function\n    : 2^256 -> 2^256\n");
    }

    #[test]
    fn a_type_that_fits_moves_back() {
        assert_format(100, "a := unit\n    : 1 -> 1", "a := unit : 1 -> 1\n");
    }

    #[test]
    fn comments_around_the_type_are_kept() {
        assert_format(
            100,
            "a := unit -- value\n-- type\n: 1 -> 1 -- end",
            "a := unit -- value\n    -- type\n    : 1 -> 1 -- end\n",
        );
        assert_format(
            100,
            "a := unit : 1 -- source\n-> 1",
            "a := unit\n    : 1 -- source\n    -> 1\n",
        );
    }
}
