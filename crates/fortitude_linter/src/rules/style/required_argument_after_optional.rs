use crate::diagnostics::{Diagnostic, Violation};
use crate::{AstRule, CheckContext, kind_ids};
use fortitude_macros::{ViolationMetadata, field, kind};
use fortitude_sitter::Node;
use fortitude_sitter::ast::types::get_name_node_of_declarator;
use ruff_macros::derive_message_formats;
use rustc_hash::FxHashSet;

/// ## What it does
/// Checks for required dummy arguments that follow an `optional` dummy argument
/// in a function or subroutine signature.
///
/// ## Why is this bad?
/// When a caller omits an optional argument, any required arguments that
/// follow it must be passed by keyword. Once a call uses a keyword argument,
/// all subsequent arguments must use keywords. Placing optional arguments
/// last lets callers pass all required arguments positionally.
///
/// ## Example
/// ```f90
/// subroutine show_values(first_arg, second_arg, third_arg)
///   integer, intent(in) :: first_arg, third_arg
///   integer, intent(in), optional :: second_arg
///
///   print *, first_arg, third_arg
///   if (present(second_arg)) print *, second_arg
/// end subroutine show_values
/// ```
///
/// Place the optional argument last.
/// ```f90
/// subroutine show_values(first_arg, third_arg, second_arg)
///   integer, intent(in) :: first_arg, third_arg
///   integer, intent(in), optional :: second_arg
///
///   print *, first_arg, third_arg
///   if (present(second_arg)) print *, second_arg
/// end subroutine show_values
/// ```
#[derive(ViolationMetadata)]
pub(crate) struct RequiredArgumentAfterOptional {
    name: String,
}

impl Violation for RequiredArgumentAfterOptional {
    #[derive_message_formats]
    fn message(&self) -> String {
        let Self { name } = self;
        format!("Required argument '{name}' follows an optional argument")
    }
}

impl AstRule for RequiredArgumentAfterOptional {
    fn check(context: &CheckContext, node: &Node) -> Option<Vec<Diagnostic>> {
        let parameters = node.child_by_field_id(field!("parameters").into())?;
        let procedure = node.parent()?;

        // Inspect only the declarations belonging to this procedure.
        let mut cursor = procedure.walk();
        let optional_declarations = procedure.named_children(&mut cursor).filter(|child| {
            matches!(
                child.kind_id(),
                kind!("variable_declaration") | kind!("variable_modification")
            ) && child
                .children_of_kind("type_qualifier", &mut child.walk())
                .any(|qualifier| qualifier.text().eq_ignore_ascii_case("optional"))
        });
        let mut optional_args = FxHashSet::default();
        for declaration in optional_declarations {
            optional_args.extend(
                declaration
                    .children_by_field_id(field!("declarator"), &mut declaration.walk())
                    .map(|declarator| {
                        get_name_node_of_declarator(&declarator)
                            .text()
                            .to_ascii_lowercase()
                    }),
            );
        }
        if optional_args.is_empty() {
            return None;
        }

        let mut seen_optional = false;
        let mut diagnostics = Vec::new();
        for parameter in parameters
            .named_children(&mut parameters.walk())
            .filter(|parameter| {
                parameter.kind_id() == kind!("identifier") && !parameter.is_missing()
            })
        {
            let name = parameter.text();
            if optional_args.contains(&name.to_ascii_lowercase()) {
                seen_optional = true;
            } else if seen_optional {
                diagnostics.push(context.create_diagnostic(
                    Self {
                        name: name.to_string(),
                    },
                    parameter,
                ));
            }
        }
        (!diagnostics.is_empty()).then_some(diagnostics)
    }

    fn entrypoints() -> Vec<u16> {
        kind_ids!["function_statement", "subroutine_statement"]
    }
}
