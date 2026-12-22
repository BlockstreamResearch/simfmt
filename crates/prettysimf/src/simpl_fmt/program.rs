use tracing::trace;

use crate::config::InnerFmtConfig;

use super::layout::{Output, Space};
use super::syntax::Program;
use super::token::Comment;

/// Writes the definitions, with the comments and blank lines between them.
///
/// Several blank lines become one, and none are added.
pub(crate) fn format_program(program: &Program<'_>, config: &InnerFmtConfig) -> String {
    let space = Space::new(config);
    let mut out = Output::default();

    for definition in &program.definitions {
        write_comments(&definition.comments, &mut out);
        if definition.blank_line_before {
            out.blank_line();
        }

        trace!(name = definition.name.text, span = ?definition.name.span, "definition");
        out.newline(0);
        definition.write(space, &mut out);
    }
    write_comments(&program.end_comments, &mut out);

    out.finish()
}

fn write_comments(comments: &[Comment<'_>], out: &mut Output) {
    for comment in comments {
        if comment.blank_line_before {
            out.blank_line();
        }
        out.comment_line(comment, 0);
    }
}

#[cfg(test)]
mod tests {
    use crate::simpl_fmt::test_utils::assert_format;

    #[test]
    fn one_definition_per_line() {
        assert_format(
            100,
            "a := unit b := iden : 1 -> 1 c : 1 -> 1",
            "a := unit\nb := iden : 1 -> 1\nc : 1 -> 1\n",
        );
    }

    #[test]
    fn blank_lines_are_collapsed_but_not_added() {
        assert_format(
            100,
            "\n\n-- a\na := unit\n\n\n\n-- b\n\n\nb := unit\n-- c\nc := unit\n\n\n-- end\n\n",
            "-- a\na := unit\n\n-- b\n\nb := unit\n-- c\nc := unit\n\n-- end\n",
        );
    }

    #[test]
    fn comments_keep_their_text_and_place() {
        assert_format(
            100,
            "  --  a  \na:=unit --b\n   --c\nunit--b := iden\n--",
            "--  a\na := unit --b\n--c\nunit--b := iden\n--\n",
        );
    }

    #[test]
    fn source_without_definitions() {
        assert_format(100, "", "");
        assert_format(100, "\n\n", "");
        assert_format(100, "\n-- only a comment", "-- only a comment\n");
    }
}
