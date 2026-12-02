//! Collect arguments that use a parameter exactly once and pass it directly on.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::treesitter::summary::{ArgumentSlot, CalleeExpr, ParameterForward};

pub(super) fn forwards<'a, 't>(
    body: Node<'t>,
    params: &[String],
    text: impl Fn(Node<'t>) -> &'a str,
    callee: impl Fn(Node<'t>) -> Option<CalleeExpr>,
) -> Vec<ParameterForward> {
    if params.is_empty() {
        return Vec::new();
    }
    let mut uses: HashMap<&str, usize> = params.iter().map(|p| (p.as_str(), 0)).collect();
    let mut pending = vec![body];
    let mut arguments = Vec::new();
    while let Some(node) = pending.pop() {
        if matches!(node.kind(), "comment" | "line_comment" | "block_comment") {
            continue;
        }
        if matches!(
            node.kind(),
            "identifier" | "shorthand_property_identifier" | "shorthand_field_identifier"
        ) && !is_label(node)
            && let Some(count) = uses.get_mut(text(node))
        {
            *count += 1;
        }
        if matches!(node.kind(), "call" | "call_expression")
            && let (Some(function), Some(args)) = (
                node.child_by_field_name("function"),
                node.child_by_field_name("arguments"),
            )
        {
            collect_args(function, args, &text, &callee, &uses, &mut arguments);
        }
        pending.extend(named_children(node));
    }
    arguments
        .into_iter()
        .filter(|edge| uses.get(edge.parameter.as_str()) == Some(&1))
        .collect()
}

fn is_label(node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        (parent.kind() == "keyword_argument" && parent.child_by_field_name("name") == Some(node))
            || (parent.kind() == "attribute"
                && parent.child_by_field_name("attribute") == Some(node))
    })
}

fn collect_args<'a, 't>(
    function: Node<'t>,
    arguments: Node<'t>,
    text: &impl Fn(Node<'t>) -> &'a str,
    callee: &impl Fn(Node<'t>) -> Option<CalleeExpr>,
    params: &HashMap<&str, usize>,
    output: &mut Vec<ParameterForward>,
) {
    let Some(callee) = callee(function) else {
        return;
    };
    for (position, arg) in named_children(arguments)
        .into_iter()
        .filter(|arg| !matches!(arg.kind(), "comment" | "line_comment" | "block_comment"))
        .enumerate()
    {
        let (slot, value) = match arg.kind() {
            "keyword_argument" => {
                let (Some(name), Some(value)) = (
                    arg.child_by_field_name("name"),
                    arg.child_by_field_name("value"),
                ) else {
                    continue;
                };
                (ArgumentSlot::Keyword(text(name).to_owned()), value)
            }
            "spread_element" | "list_splat" | "dictionary_splat" | "variadic_argument" => break,
            _ => (ArgumentSlot::Position(position), arg),
        };
        let mut value = value;
        while value.kind() == "parenthesized_expression" {
            let Some(inner) = value.named_child(0) else {
                break;
            };
            value = inner;
        }
        if value.kind() == "identifier" && params.contains_key(text(value)) {
            output.push(ParameterForward {
                parameter: text(value).to_owned(),
                callee: callee.clone(),
                slot,
            });
        }
    }
}

fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    node.named_children(&mut node.walk()).collect()
}
