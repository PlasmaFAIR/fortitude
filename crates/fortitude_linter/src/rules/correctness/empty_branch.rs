use crate::diagnostics::{Diagnostic, Edit, Fix, FixAvailability, Violation};
use crate::fix::edits::delete_range;
use crate::{AstRule, CheckContext, kind_ids};
use fortitude_macros::{ViolationMetadata, kw};
use fortitude_sitter::Node;
use fortitude_sitter::traits::TextRanged;
use ruff_macros::derive_message_formats;
use ruff_source_file::LineRanges;
use ruff_text_size::{TextRange, TextSize};

/// ## What it does
/// Checks for `if`, `else if` and `else` branches that contain no statements.
/// Branches that only contain comments are also reported.
///
/// ## Why is this bad?
/// An empty branch is usually left over from code that was removed or commented
/// out, or from something that was forgotten. If the branch is meant to do
/// nothing, say so explicitly with a `continue` statement.
///
/// ## Example
/// ```f90
/// if (flag) then
///     call do_something()
/// else
/// end if
/// ```
///
/// Use instead:
/// ```f90
/// if (flag) then
///     call do_something()
/// end if
/// ```
///
/// Or, if the empty branch is intentional:
/// ```f90
/// if (flag) then
///     call do_something()
/// else
///     continue
/// end if
/// ```
///
/// ## Fix safety
/// Empty `else` branches without comments are removed, and an empty `if` branch
/// followed by a plain `else` is inverted. Both fixes are safe. Branches with
/// comments and empty `else if` branches only get display-only fixes that show
/// an inserted `continue`.
#[derive(ViolationMetadata)]
pub(crate) struct EmptyBranch {
    branch: String,
}

impl Violation for EmptyBranch {
    const FIX_AVAILABILITY: FixAvailability = FixAvailability::Sometimes;

    #[derive_message_formats]
    fn message(&self) -> String {
        let Self { branch } = self;
        format!("Empty `{branch}` branch")
    }

    fn fix_title(&self) -> Option<String> {
        Some("Remove empty branch or insert `continue`".to_string())
    }
}

impl AstRule for EmptyBranch {
    fn check(context: &CheckContext, node: &Node) -> Option<Vec<Diagnostic>> {
        if has_statements(node) {
            return None;
        }

        let (branch, range) = match node.kind() {
            "if_statement" => {
                let mut cursor = node.walk();
                let then = node
                    .children(&mut cursor)
                    .find(|child| child.kind_id() == kw!("then"))?;
                (
                    "if",
                    TextRange::new(node.start_textsize(), then.end_textsize()),
                )
            }
            "elseif_clause" => ("else if", node.textrange()),
            "else_clause" => ("else", node.textrange()),
            _ => return None,
        };

        let mut diagnostic = context.create_diagnostic(
            Self {
                branch: branch.to_string(),
            },
            range,
        );

        if let Some(fix) = safe_fix(context.source_text(), node) {
            diagnostic = diagnostic.with_fix(fix);
        } else if let Some(fix) = display_only_fix(context, node) {
            diagnostic.help("Delete the branch instead if it is not needed".to_string());
            diagnostic = diagnostic.with_fix(fix);
        }

        some_vec!(diagnostic)
    }

    fn entrypoints() -> Vec<u16> {
        kind_ids!["if_statement", "elseif_clause", "else_clause"]
    }
}

/// The two simple cases that can be fixed automatically
fn safe_fix(src: &str, node: &Node) -> Option<Fix> {
    if has_comments(node) {
        return None;
    }
    match node.kind() {
        "else_clause" => Some(Fix::safe_edit(delete_range(node.textrange(), src))),
        "if_statement" => invert_condition_fix(src, node),
        _ => None,
    }
}

/// `if (c) then / else / body / end if` -> `if (.not. (c)) then / body / end if`
fn invert_condition_fix(src: &str, node: &Node) -> Option<Fix> {
    let mut cursor = node.walk();
    let mut condition = None;
    let mut else_clause = None;
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "parenthesized_expression" if condition.is_none() => condition = Some(child),
            // Inverting would change which branch runs
            "elseif_clause" => return None,
            "else_clause" => {
                else_clause = Some(child);
                break;
            }
            _ => {}
        }
    }
    let condition = condition?;
    let else_clause = else_clause?;

    if !has_statements(&else_clause) || has_comments(&else_clause) {
        return None;
    }

    let mut else_cursor = else_clause.walk();
    let else_keyword = else_clause
        .children(&mut else_cursor)
        .find(|child| child.kind_id() == kw!("else"))?;

    let invert = condition.edit_replacement(format!("(.not. {})", &src[condition.textrange()]));
    let remove_else = delete_range(else_keyword.textrange(), src);

    Some(Fix::safe_edits(invert, [remove_else]))
}

/// Display-only fix that inserts `continue` on the line after the branch header
fn display_only_fix(context: &CheckContext, node: &Node) -> Option<Fix> {
    let src = context.source_text();
    let header_end = header_end(node)?;
    let indent: String = src[TextRange::new(src.line_start(header_end), header_end)]
        .chars()
        .take_while(|c| c.is_whitespace())
        .collect();
    let stylist = context.stylist();
    let content = format!(
        "{indent}{}continue{}",
        stylist.indentation().as_str(),
        stylist.line_ending().as_str()
    );
    let edit = Edit::insertion(content, src.full_line_end(header_end));
    Some(Fix::unsafe_edit(edit).with_applicability(ruff_diagnostics::Applicability::DisplayOnly))
}

/// End of the keyword that opens a branch: `else` for `else`, `then` otherwise
fn header_end(node: &Node) -> Option<TextSize> {
    let keyword = if node.kind() == "else_clause" {
        kw!("else")
    } else {
        kw!("then")
    };
    let mut cursor = node.walk();
    node.children(&mut cursor)
        .find(|child| child.kind_id() == keyword)
        .map(|child| child.end_textsize())
}

/// Does this branch contain anything besides comments and its own header?
fn has_statements(node: &Node) -> bool {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            // Reached the end of this branch
            "elseif_clause" | "else_clause" | "end_if_statement" => break,
            // Header parts and comments are not statements
            "comment"
            | "block_label_start_expression"
            | "parenthesized_expression"
            | "identifier" => {}
            _ => return true,
        }
    }
    false
}

/// Does this branch contain a comment?
fn has_comments(node: &Node) -> bool {
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        match child.kind() {
            "elseif_clause" | "else_clause" | "end_if_statement" => break,
            "comment" => return true,
            _ => {}
        }
    }
    // The grammar puts a comment after an empty `else` or `else if` outside the clause
    matches!(node.kind(), "elseif_clause" | "else_clause")
        && node
            .next_named_sibling()
            .is_some_and(|next| next.kind() == "comment")
}
