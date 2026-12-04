use super::super::error_go::{declared_results, error_guard};
use tree_sitter::Node;

use super::{Finding, children, literal, returned, text};

/// Whether the function around `node` returns nothing but an error.
fn only_returns_error(node: Node<'_>, source: &str) -> bool {
    let mut parent = node.parent();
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
        .filter_map(|&node| {
            if node.kind() != "if_statement" {
                return None;
            }
            let body = error_guard(node, &known, source, true)?;
            if only_returns_error(node, source) {
                // The literal is the error result itself, not substituted data.
                return None;
            }
            literal(returned(body)?).then_some((
                node,
                "fallback",
                "An error branch substitutes a default value",
            ))
        })
        .collect()
}
