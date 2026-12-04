use std::collections::HashSet;

use tree_sitter::Node;

use super::{Finding, children, in_child, no_action, text};

/// The functions of a file that return a `Result`: free functions by the
/// module that declares them, and methods by name.
struct Declared<'a> {
    functions: HashSet<(usize, &'a str)>,
    methods: HashSet<&'a str>,
}

/// The module body that `node` is declared or called in: a `mod` block or
/// the file.
fn module_of(node: Node<'_>) -> usize {
    let mut parent = node.parent();
    while let Some(outer) = parent {
        if outer.kind() == "source_file"
            || (outer.kind() == "declaration_list"
                && outer.parent().is_some_and(|item| item.kind() == "mod_item"))
        {
            return outer.id();
        }
        parent = outer.parent();
    }
    node.id()
}

fn declared_results<'a>(nodes: &[Node<'_>], source: &'a str) -> Declared<'a> {
    let mut declared = Declared {
        functions: HashSet::new(),
        methods: HashSet::new(),
    };
    for node in nodes {
        let (Some(result), Some(name)) = (
            node.child_by_field_name("return_type"),
            node.child_by_field_name("name"),
        ) else {
            continue;
        };
        if node.kind() != "function_item" || !result_type(text(result, source)) {
            continue;
        }
        let name = text(name, source);
        let in_impl = node
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|item| matches!(item.kind(), "impl_item" | "trait_item"));
        if in_impl {
            declared.methods.insert(name);
        } else {
            declared.functions.insert((module_of(*node), name));
        }
    }
    declared
}

fn result_type(ty: &str) -> bool {
    ty.split('<')
        .next()
        .is_some_and(|head| head.rsplit("::").next() == Some("Result"))
}

fn called(node: Node<'_>) -> Option<Node<'_>> {
    if node.kind() != "call_expression" {
        return None;
    }
    let callee = node.child_by_field_name("function")?;
    if callee.kind() == "generic_function" {
        callee.child_by_field_name("function")
    } else {
        Some(callee)
    }
}

fn method<'a, 's>(node: Node<'a>, source: &'s str) -> Option<(Node<'a>, &'s str)> {
    let callee = called(node)?;
    Some((
        callee.child_by_field_name("value")?,
        text(callee.child_by_field_name("field")?, source),
    ))
}

fn known_result(node: Node<'_>, names: &Declared<'_>, source: &str) -> bool {
    if let Some((receiver, name)) = method(node, source) {
        return match name {
            "parse" => true,
            _ if text(receiver, source) == "self" && names.methods.contains(name) => true,
            "map" | "map_err" | "and_then" | "or_else" | "inspect" | "inspect_err" => {
                known_result(receiver, names, source)
            }
            _ => false,
        };
    }
    if let Some(callee) = called(node) {
        let target = text(callee, source)
            .strip_prefix("std::")
            .unwrap_or_else(|| text(callee, source));
        let declared = match callee.kind() {
            "identifier" => names.functions.contains(&(module_of(node), target)),
            _ => target
                .strip_prefix("Self::")
                .is_some_and(|method| names.methods.contains(method)),
        };
        return declared
            || matches!(
                target,
                "Ok" | "Err"
                    | "fs::write"
                    | "fs::read"
                    | "fs::read_to_string"
                    | "fs::remove_file"
                    | "fs::metadata"
                    | "fs::create_dir"
                    | "fs::create_dir_all"
                    | "fs::remove_dir_all"
                    | "File::open"
                    | "File::create"
                    | "from_utf8"
                    | "str::from_utf8"
                    | "String::from_utf8"
            );
    }

    if node.kind() != "identifier" {
        return false;
    }
    let name = text(node, source);
    let Some(block) = enclosing_block(node) else {
        return false;
    };
    children(block)
        .into_iter()
        .rev()
        .filter(|decl| decl.start_byte() < node.start_byte() && decl.kind() == "let_declaration")
        .find(|decl| {
            decl.child_by_field_name("pattern")
                .is_some_and(|pat| text(pat, source) == name)
        })
        .is_some_and(|decl| {
            decl.child_by_field_name("type")
                .is_some_and(|ty| result_type(text(ty, source)))
                || decl.child_by_field_name("value").is_some_and(|value| {
                    called(value).is_some() && known_result(value, names, source)
                })
        })
}

fn enclosing_block(mut node: Node<'_>) -> Option<Node<'_>> {
    while let Some(parent) = node.parent() {
        if parent.kind() == "block" {
            return Some(parent);
        }
        node = parent;
    }
    None
}

fn err_pattern(node: Node<'_>, source: &str) -> bool {
    node.kind() == "tuple_struct_pattern"
        && node
            .child_by_field_name("type")
            .is_some_and(|name| text(name, source).rsplit("::").next() == Some("Err"))
}

fn error_arm<'a>(node: Node<'a>, source: &str) -> Option<Node<'a>> {
    let pattern = node.child_by_field_name("pattern")?;
    if pattern.child_by_field_name("condition").is_some()
        || !pattern
            .named_child(0)
            .is_some_and(|pattern| err_pattern(pattern, source))
    {
        return None;
    }
    node.child_by_field_name("value")
}

pub(super) fn find<'a>(nodes: &[Node<'a>], source: &str) -> Vec<Finding<'a>> {
    let known = declared_results(nodes, source);
    nodes
        .iter()
        .filter_map(|&node| match node.kind() {
            "match_arm" if error_arm(node, source).is_some_and(|body| no_action(body, source)) => {
                Some((
                    node,
                    "handler",
                    "An Err match arm discards the failure without recovery",
                ))
            }
            "if_expression" => {
                let condition = node.child_by_field_name("condition")?;
                let pattern = condition.child_by_field_name("pattern")?;
                let body = node.child_by_field_name("consequence")?;
                (condition.kind() == "let_condition"
                    && err_pattern(pattern, source)
                    && no_action(body, source))
                .then_some((
                    node,
                    "handler",
                    "An Err branch discards the failure without recovery",
                ))
            }
            "let_declaration" => {
                let pattern = node.child_by_field_name("pattern")?;
                let value = node.child_by_field_name("value")?;
                (text(pattern, source) == "_" && known_result(value, &known, source)).then_some((
                    node,
                    "discard",
                    "A fallible result is assigned to the wildcard pattern",
                ))
            }
            "call_expression" if in_child(node, "expression_statement") => {
                let erased = method(node, source).is_some_and(|(receiver, name)| {
                    name == "ok" && known_result(receiver, &known, source)
                });
                (erased || known_result(node, &known, source)).then_some((
                    node,
                    "discard",
                    "The error of a fallible result is discarded",
                ))
            }
            _ => None,
        })
        .collect()
}
