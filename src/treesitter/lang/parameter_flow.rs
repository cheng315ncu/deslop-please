//! Collect arguments that pass a parameter directly on, for parameters that
//! the body uses for nothing else.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use tree_sitter::Node;

use crate::treesitter::summary::{ArgumentSlot, CalleeExpr, ParameterForward};

/// Parameter names a nested function or closure binds again, so that a use of
/// the name inside it is not a use of the outer parameter.
type Shadowed = Rc<HashSet<String>>;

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
    let mut pending: Vec<(Node<'t>, Shadowed)> = vec![(body, Shadowed::default())];
    let mut arguments = Vec::new();
    while let Some((node, shadowed)) = pending.pop() {
        if matches!(node.kind(), "comment" | "line_comment" | "block_comment")
            // A Rust `fn` item nested in a body cannot see the outer parameters.
            || (node.kind() == "function_item" && node != body)
        {
            continue;
        }
        let shadowed = match rebound(node, &text, &uses) {
            Some(names) if !names.is_empty() => {
                Rc::new(shadowed.iter().cloned().chain(names).collect())
            }
            _ => shadowed,
        };
        if matches!(
            node.kind(),
            "identifier" | "shorthand_property_identifier" | "shorthand_field_identifier"
        ) && !is_label(node)
            && !shadowed.contains(text(node))
            && let Some(count) = uses.get_mut(text(node))
        {
            *count += 1;
        }
        if is_format_string(node) {
            for name in format_arguments(text(node)) {
                if !shadowed.contains(name)
                    && let Some(count) = uses.get_mut(name)
                {
                    *count += 1;
                }
            }
        }
        if matches!(node.kind(), "call" | "call_expression")
            && let (Some(function), Some(args)) = (
                node.child_by_field_name("function"),
                node.child_by_field_name("arguments"),
            )
        {
            let call = Call {
                function,
                arguments: args,
                shadowed: &shadowed,
            };
            collect_args(call, &text, &callee, &uses, &mut arguments);
        }
        pending.extend(
            named_children(node)
                .into_iter()
                .map(|child| (child, shadowed.clone())),
        );
    }
    let mut sites: HashMap<&str, Vec<Node<'t>>> = HashMap::new();
    for (edge, site) in &arguments {
        if let Some(param) = params.iter().find(|param| **param == edge.parameter) {
            sites.entry(param.as_str()).or_default().push(*site);
        }
    }
    // Keep a parameter's forwards only when passing it on is all the body
    // does with it, to one callee on any path through the body.
    arguments
        .into_iter()
        .filter(|(edge, _)| {
            let name = edge.parameter.as_str();
            let sites = sites.get(name).map_or(&[][..], Vec::as_slice);
            uses.get(name) == Some(&sites.len())
                && sites
                    .iter()
                    .enumerate()
                    .all(|(index, &a)| sites[index + 1..].iter().all(|&b| on_other_branches(a, b)))
        })
        .map(|(edge, _)| edge)
        .collect()
}

/// Whether no run of the body reaches both `a` and `b`: they are on
/// different branches of one `if`, conditional expression, `match` or `switch`.
fn on_other_branches(a: Node<'_>, b: Node<'_>) -> bool {
    let above_a: Vec<Node<'_>> = std::iter::successors(Some(a), Node::parent).collect();
    let mut below = b;
    while let Some(parent) = below.parent() {
        if let Some(index) = above_a.iter().position(|&node| node == parent) {
            let Some(index) = index.checked_sub(1) else {
                return false;
            };
            return branches(parent, above_a[index], below);
        }
        below = parent;
    }
    false
}

/// Whether `a` and `b`, children of `parent`, are two of its branches.
fn branches(parent: Node<'_>, a: Node<'_>, b: Node<'_>) -> bool {
    let arm = |node: Node<'_>| {
        matches!(
            node.kind(),
            "match_arm"
                | "case_clause"
                | "switch_case"
                | "switch_default"
                | "expression_case"
                | "type_case"
                | "default_case"
        )
    };
    match parent.kind() {
        "if_expression" | "if_statement" | "ternary_expression" => parent
            .child_by_field_name("condition")
            .is_some_and(|condition| condition != a && condition != b),
        // Python's `x if condition else y`.
        "conditional_expression" => {
            let children = named_children(parent);
            let ends = (children.first().copied(), children.last().copied());
            ends == (Some(a), Some(b)) || ends == (Some(b), Some(a))
        }
        _ => arm(a) && arm(b),
    }
}

/// The tracked parameter names a nested function or closure binds again.
fn rebound<'a, 't>(
    node: Node<'t>,
    text: &impl Fn(Node<'t>) -> &'a str,
    uses: &HashMap<&str, usize>,
) -> Option<Vec<String>> {
    if !matches!(
        node.kind(),
        "closure_expression"
            | "function_definition"
            | "lambda"
            | "arrow_function"
            | "function_expression"
            | "function_declaration"
            | "generator_function"
            | "generator_function_declaration"
            | "method_definition"
            | "func_literal"
    ) {
        return None;
    }
    let parameters = node
        .child_by_field_name("parameters")
        .or_else(|| node.child_by_field_name("parameter"))?;
    let mut names = Vec::new();
    let mut pending = vec![parameters];
    while let Some(node) = pending.pop() {
        if matches!(
            node.kind(),
            "identifier" | "shorthand_property_identifier_pattern"
        ) && uses.contains_key(text(node))
        {
            names.push(text(node).to_owned());
        }
        // Types and default values are not bindings.
        for index in 0..node.child_count() {
            let field = node.field_name_for_child(index as u32);
            if let Some(child) = node.child(index)
                && child.is_named()
                && !matches!(field, Some("type" | "value" | "default"))
            {
                pending.push(child);
            }
        }
    }
    Some(names)
}

/// A Rust string literal in a macro call, where `{name}` reads `name`.
fn is_format_string(node: Node<'_>) -> bool {
    node.kind() == "string_literal" && node.parent().is_some_and(|p| p.kind() == "token_tree")
}

/// The names a format string reads inline: `x` and `w` in `"{x:>w$}"`.
fn format_arguments(literal: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = literal;
    while let Some(open) = rest.find('{') {
        rest = &rest[open + 1..];
        if let Some(escaped) = rest.strip_prefix('{') {
            rest = escaped;
            continue;
        }
        let Some(close) = rest.find('}') else {
            break;
        };
        let placeholder = &rest[..close];
        rest = &rest[close + 1..];
        let (argument, spec) = placeholder.split_once(':').unwrap_or((placeholder, ""));
        names.push(argument.trim());
        let mut counts = spec.split('$').collect::<Vec<_>>();
        counts.pop();
        names.extend(counts.into_iter().map(|before| {
            let start = before
                .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
                .map_or(0, |index| index + 1);
            &before[start..]
        }));
    }
    names
        .into_iter()
        .filter(|name| name.starts_with(|c: char| c.is_alphabetic() || c == '_'))
        .collect()
}

fn is_label(node: Node<'_>) -> bool {
    node.parent().is_some_and(|parent| {
        (parent.kind() == "keyword_argument" && parent.child_by_field_name("name") == Some(node))
            || (parent.kind() == "attribute"
                && parent.child_by_field_name("attribute") == Some(node))
    })
}

/// A call's callee and arguments, and the names rebound where it is made.
struct Call<'t, 's> {
    function: Node<'t>,
    arguments: Node<'t>,
    shadowed: &'s HashSet<String>,
}

fn collect_args<'a, 't>(
    call: Call<'t, '_>,
    text: &impl Fn(Node<'t>) -> &'a str,
    callee: &impl Fn(Node<'t>) -> Option<CalleeExpr>,
    params: &HashMap<&str, usize>,
    output: &mut Vec<(ParameterForward, Node<'t>)>,
) {
    let Some(callee) = callee(call.function) else {
        return;
    };
    for (position, arg) in named_children(call.arguments)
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
        // `(x)` and Rust's `&x` pass `x` on unchanged.
        let mut value = value;
        while let Some(inner) = match value.kind() {
            "parenthesized_expression" => value.named_child(0),
            "reference_expression" => value.child_by_field_name("value"),
            _ => None,
        } {
            value = inner;
        }
        let name = text(value);
        if value.kind() == "identifier"
            && params.contains_key(name)
            && !call.shadowed.contains(name)
        {
            let edge = ParameterForward {
                parameter: name.to_owned(),
                callee: callee.clone(),
                slot,
            };
            output.push((edge, value));
        }
    }
}

fn named_children(node: Node<'_>) -> Vec<Node<'_>> {
    node.named_children(&mut node.walk()).collect()
}

#[cfg(test)]
mod tests {
    use super::format_arguments;

    #[test]
    fn format_strings_read_their_inline_arguments() {
        assert_eq!(
            format_arguments(r#""{cfg} {{x}} {:?} {0} {n:>w$.p$}""#),
            ["cfg", "n", "w", "p"]
        );
    }
}
