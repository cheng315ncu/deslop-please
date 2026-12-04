use super::super::error_go::{assignments, declared_results, error_guard, result};
use tree_sitter::Node;

use super::{Finding, children, no_action, text};

/// Whether `body` only returns a nil error from a function whose sole result
/// is an error, so the failure it guards never reaches the caller.
fn returns_nil_error(guard: Node<'_>, body: Node<'_>, source: &str) -> bool {
    let mut statements = children(body);
    if let [list] = statements[..]
        && list.kind() == "statement_list"
    {
        statements = children(list);
    }
    let [statement] = statements[..] else {
        return false;
    };
    let returned = children(statement);
    if statement.kind() != "return_statement"
        || returned.len() != 1
        || text(returned[0], source) != "nil"
    {
        return false;
    }
    let mut parent = guard.parent();
    while let Some(outer) = parent {
        if matches!(
            outer.kind(),
            "function_declaration" | "method_declaration" | "func_literal"
        ) {
            return outer
                .child_by_field_name("result")
                .is_some_and(|result| text(result, source) == "error");
        }
        parent = outer.parent();
    }
    false
}

pub(super) fn find<'a>(nodes: &[Node<'a>], source: &str) -> Vec<Finding<'a>> {
    let known = declared_results(nodes, source);
    nodes
        .iter()
        .filter_map(|&node| match node.kind() {
            "assignment_statement" | "short_var_declaration" => {
                assignments(node, &known, source, false)
                    .into_iter()
                    .any(|(slot, error)| error && text(slot, source) == "_")
                    .then_some((
                        node,
                        "discard",
                        "An error result is assigned to the blank identifier",
                    ))
            }
            "expression_statement" => children(node)
                .into_iter()
                .any(|expr| result(expr, &known, source, false).contains(&true))
                .then_some((node, "discard", "A call's error result is discarded")),
            "if_statement"
                if error_guard(node, &known, source, false).is_some_and(|body| {
                    no_action(body, source) || returns_nil_error(node, body, source)
                }) =>
            {
                Some((
                    node,
                    "handler",
                    "An error branch discards the failure without recovery",
                ))
            }
            _ => None,
        })
        .collect()
}
