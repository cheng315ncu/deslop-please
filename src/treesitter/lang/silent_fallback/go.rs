use std::collections::HashMap;

use tree_sitter::Node;

use super::{Finding, children, literal, returned, text};

type CallResults<'a> = HashMap<&'a str, Vec<bool>>;

fn declared_results<'a>(nodes: &[Node<'_>], source: &'a str) -> CallResults<'a> {
    nodes
        .iter()
        .filter_map(|node| {
            if !matches!(node.kind(), "function_declaration" | "method_declaration") {
                return None;
            }
            let name = text(node.child_by_field_name("name")?, source);
            let ty = node.child_by_field_name("result")?;
            let results = if ty.kind() == "parameter_list" {
                let mut results = Vec::new();
                for param in children(ty) {
                    let is_error = param
                        .child_by_field_name("type")
                        .is_some_and(|ty| text(ty, source) == "error");
                    let mut cursor = param.walk();
                    let count = param
                        .children_by_field_name("name", &mut cursor)
                        .count()
                        .max(1);
                    results.extend(std::iter::repeat_n(is_error, count));
                }
                results
            } else {
                vec![text(ty, source) == "error"]
            };
            Some((name, results))
        })
        .collect()
}

fn result<'a>(node: Node<'_>, known: &'a CallResults<'_>, source: &str) -> &'a [bool] {
    if node.kind() != "call_expression" {
        return &[];
    }
    let Some(callee) = node.child_by_field_name("function") else {
        return &[];
    };
    match text(callee, source) {
        "strconv.Atoi" | "strconv.ParseInt" | "strconv.ParseUint" | "strconv.ParseFloat"
        | "strconv.ParseBool" | "os.ReadFile" | "os.Open" | "os.Create" | "os.Stat"
        | "io.ReadAll" | "fmt.Fprintf" | "fmt.Fprintln" | "fmt.Fprint" => &[false, true],
        "os.WriteFile" | "os.Remove" | "os.RemoveAll" | "os.Mkdir" | "os.MkdirAll"
        | "os.Rename" | "json.Unmarshal" | "errors.New" | "fmt.Errorf" => &[true],
        name => known
            .get(name)
            .or_else(|| {
                // A method declared in the file, called through any receiver.
                let method = callee.child_by_field_name("field")?;
                known.get(text(method, source))
            })
            .map_or(&[], Vec::as_slice),
    }
}

fn assignments<'a>(node: Node<'a>, known: &CallResults<'_>, source: &str) -> Vec<(Node<'a>, bool)> {
    if !matches!(
        node.kind(),
        "short_var_declaration" | "assignment_statement"
    ) {
        return Vec::new();
    }
    let (Some(left), Some(right)) = (
        node.child_by_field_name("left"),
        node.child_by_field_name("right"),
    ) else {
        return Vec::new();
    };
    let lhs = children(left);
    let rhs = children(right);
    if let [call] = rhs.as_slice() {
        let positions = result(*call, known, source);
        if positions.len() == lhs.len() {
            return lhs.into_iter().zip(positions.iter().copied()).collect();
        }
    }
    lhs.into_iter().map(|name| (name, false)).collect()
}

fn error_guard<'a>(node: Node<'a>, known: &CallResults<'_>, source: &str) -> Option<Node<'a>> {
    let condition = node.child_by_field_name("condition")?;
    let op = condition.child_by_field_name("operator")?;
    if text(op, source) != "!=" {
        return None;
    }
    let left = condition.child_by_field_name("left")?;
    let right = condition.child_by_field_name("right")?;
    let variable = match (left.kind(), right.kind()) {
        ("identifier", "nil") => text(left, source),
        ("nil", "identifier") => text(right, source),
        _ => return None,
    };
    let lookup = |stmt| {
        assignments(stmt, known, source)
            .into_iter()
            .find_map(|(name, error)| (text(name, source) == variable).then_some(error))
    };
    let mut parent = node;
    let mut evidence = node.child_by_field_name("initializer").and_then(lookup);
    while evidence.is_none() {
        let mut sibling = parent.prev_named_sibling();
        while let Some(stmt) = sibling {
            if let Some(assigned) = lookup(stmt) {
                evidence = Some(assigned);
                break;
            }
            sibling = stmt.prev_named_sibling();
        }
        let Some(outer) = parent.parent() else {
            break;
        };
        if matches!(
            outer.kind(),
            "function_declaration" | "method_declaration" | "func_literal"
        ) {
            if evidence.is_none() {
                evidence = outer.child_by_field_name("parameters").map(|params| {
                    children(params).into_iter().any(|param| {
                        let mut cursor = param.walk();
                        param
                            .child_by_field_name("type")
                            .is_some_and(|ty| text(ty, source) == "error")
                            && param
                                .children_by_field_name("name", &mut cursor)
                                .any(|name| text(name, source) == variable)
                    })
                });
            }
            break;
        }
        parent = outer;
    }
    evidence.filter(|is_error| *is_error)?;
    node.child_by_field_name("consequence")
}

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
            let body = error_guard(node, &known, source)?;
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
