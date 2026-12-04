use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::ops::Range;

use tree_sitter::Node;

use crate::model::{Language, StructuralBody};

pub(super) fn collect(
    root: Node<'_>,
    source: &str,
    language: Language,
) -> Vec<(usize, StructuralBody)> {
    let mut facts = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        pending.extend(node.named_children(&mut node.walk()));
        if is_function(node)
            && let Some(fact) = function_body(node, source, language)
        {
            facts.push((node.start_byte(), fact));
        }
    }
    facts
}

fn is_function(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "function_item"
            | "function_declaration"
            | "method_declaration"
            | "function_definition"
            | "generator_function_declaration"
            | "method_definition"
            | "arrow_function"
            | "function_expression"
            | "generator_function"
            | "func_literal"
            | "closure_expression"
            | "lambda"
    )
}

fn code<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or_default()
}

fn function_body(node: Node<'_>, source: &str, language: Language) -> Option<StructuralBody> {
    let body = node.child_by_field_name("body")?;
    if body.end_position().row - body.start_position().row < 20 || code_lines(body) <= 20 {
        return None;
    }
    let name = node.child_by_field_name("name").or_else(|| {
        let parent = node.parent()?;
        if parent.kind() == "variable_declarator" {
            parent.child_by_field_name("name")
        } else {
            None
        }
    })?;
    let mut names = vec![code(name, source)];
    names.extend(receiver_type(node, source));
    let mut ancestor = node.parent();
    while let Some(parent) = ancestor {
        if let Some(qualifier) = parent
            .child_by_field_name(if parent.kind() == "impl_item" {
                "type"
            } else {
                "name"
            })
            .filter(|_| {
                is_function(parent)
                    || matches!(
                        parent.kind(),
                        "impl_item" | "class_declaration" | "class_definition" | "mod_item"
                    )
            })
        {
            names.push(code(qualifier, source));
        }
        ancestor = parent.parent();
    }
    names.reverse();
    let mut binders = Binders::default();
    let visible = body.byte_range();
    for field in ["receiver", "parameters", "parameter", "result"] {
        if let Some(params) = node.child_by_field_name(field) {
            parameters(params, source, language, &visible, &mut binders);
        }
    }
    if !locals(body, source, language, &mut binders) {
        return None;
    }
    let mut normalized = String::new();
    normalize(body, source, &binders, &mut normalized);
    Some(StructuralBody {
        name: names.join("::"),
        line: (node.start_position().row + 1) as u32,
        language,
        normalized,
    })
}

/// The type a Go method's receiver names, so methods on different types keep apart.
fn receiver_type<'a>(node: Node<'_>, source: &'a str) -> Option<&'a str> {
    let receiver = node
        .child_by_field_name("receiver")?
        .named_children(&mut node.walk())
        .find(|param| param.kind() == "parameter_declaration")?;
    Some(code(receiver.child_by_field_name("type")?, source).trim_start_matches('*'))
}

/// The rows holding code in `body`: a comment adds none, a token spanning rows
/// (a multi-line string or docstring) adds only its first, and the braces that
/// delimit the body add none, so every language counts the same lines.
fn code_lines(body: Node<'_>) -> usize {
    let mut rows = BTreeSet::new();
    let mut pending: Vec<Node<'_>> = body
        .children(&mut body.walk())
        .filter(|child| child.is_named() || !matches!(child.kind(), "{" | "}"))
        .collect();
    while let Some(node) = pending.pop() {
        if matches!(node.kind(), "comment" | "line_comment" | "block_comment") {
            continue;
        }
        if node.child_count() == 0 || literal(node).is_some() {
            rows.insert(node.start_position().row);
        } else {
            pending.extend(node.children(&mut node.walk()));
        }
    }
    rows.len()
}

struct Binding {
    index: usize,
    definition: Range<usize>,
    visible: Range<usize>,
}

impl Binding {
    fn includes(&self, byte: usize) -> bool {
        self.definition.contains(&byte) || self.visible.contains(&byte)
    }
}

/// Every local binding in a body, numbered in source order. One name may be
/// bound many times: by shadowing, in a nested function or in a match arm.
#[derive(Default)]
struct Binders<'a> {
    by_name: BTreeMap<&'a str, Vec<Binding>>,
    count: usize,
}

impl<'a> Binders<'a> {
    fn add(&mut self, name: &'a str, definition: Range<usize>, visible: Range<usize>) {
        self.by_name.entry(name).or_default().push(Binding {
            index: self.count,
            definition,
            visible,
        });
        self.count += 1;
    }

    fn is_bound(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// The binding a use of `name` at `byte` refers to: the innermost one in scope.
    fn resolve(&self, name: &str, byte: usize) -> Option<usize> {
        self.by_name
            .get(name)?
            .iter()
            .filter(|binding| binding.includes(byte))
            .max_by_key(|binding| binding.definition.start)
            .map(|binding| binding.index)
    }
}

fn parameters<'a>(
    params: Node<'_>,
    source: &'a str,
    language: Language,
    visible: &Range<usize>,
    binders: &mut Binders<'a>,
) {
    if params.kind() == "identifier" {
        bind(params, source, language, visible, binders);
    }
    for param in params.named_children(&mut params.walk()) {
        if let Some(pattern) = param.child_by_field_name("pattern") {
            bind(pattern, source, language, visible, binders);
        } else if matches!(
            param.kind(),
            "parameter_declaration" | "variadic_parameter_declaration"
        ) {
            for name in param.children_by_field_name("name", &mut param.walk()) {
                bind(name, source, language, visible, binders);
            }
        } else if let Some(name) = param.child_by_field_name("name") {
            bind(name, source, language, visible, binders);
        } else if param.kind() == "typed_parameter" {
            if let Some(pattern) = param.named_child(0) {
                bind(pattern, source, language, visible, binders);
            }
        } else {
            bind(param, source, language, visible, binders);
        }
    }
}

fn is_binding_pattern(kind: &str) -> bool {
    matches!(
        kind,
        "tuple_pattern"
            | "slice_pattern"
            | "array_pattern"
            | "pattern_list"
            | "list_pattern"
            | "expression_list"
            | "rest_pattern"
            | "list_splat_pattern"
            | "dictionary_splat_pattern"
            | "mut_pattern"
            | "ref_pattern"
            | "reference_pattern"
            | "tuple_struct_pattern"
            | "struct_pattern"
            | "field_pattern"
            | "captured_pattern"
            | "or_pattern"
            | "match_pattern"
            | "parenthesized_pattern"
            | "object_pattern"
            | "pair_pattern"
            | "assignment_pattern"
            | "as_pattern_target"
    )
}

/// Bind the names a pattern introduces. A struct or variant path, an object
/// key and a default value introduce none; in Rust neither does a capitalized
/// name, which is a constant or a unit variant.
fn bind<'a>(
    node: Node<'_>,
    source: &'a str,
    language: Language,
    visible: &Range<usize>,
    binders: &mut Binders<'a>,
) {
    if node.kind() == "identifier" {
        let name = code(node, source);
        let constant = language == Language::Rust && name.starts_with(char::is_uppercase);
        // Python rebinds a function's one variable rather than shadowing it.
        let rebinding = language == Language::Python && binders.is_bound(name);
        if name != "_" && !constant && !rebinding {
            binders.add(name, node.byte_range(), visible.clone());
        }
        return;
    }
    if !is_binding_pattern(node.kind()) {
        return;
    }
    let mut cursor = node.walk();
    if !cursor.goto_first_child() {
        return;
    }
    loop {
        let child = cursor.node();
        if child.is_named() && !matches!(cursor.field_name(), Some("type" | "key" | "right")) {
            bind(child, source, language, visible, binders);
        }
        if !cursor.goto_next_sibling() {
            break;
        }
    }
}

fn locals<'a>(
    body: Node<'_>,
    source: &'a str,
    language: Language,
    binders: &mut Binders<'a>,
) -> bool {
    let mut pending = vec![body];
    while let Some(node) = pending.pop() {
        if matches!(node.kind(), "global_statement" | "nonlocal_statement") {
            return false;
        }
        if node != body && is_function(node) {
            // A nested function binds its name in the body and its parameters in its own.
            if let Some(name) = node.child_by_field_name("name") {
                bind(name, source, language, &body.byte_range(), binders);
            }
            let inner = node
                .child_by_field_name("body")
                .map_or(node.byte_range(), |inner| inner.byte_range());
            for field in ["parameters", "parameter"] {
                if let Some(params) = node.child_by_field_name(field) {
                    parameters(params, source, language, &inner, binders);
                }
            }
        }
        let field = match (language, node.kind()) {
            (Language::Rust, "let_declaration" | "for_expression" | "let_condition") => "pattern",
            (Language::Rust, "match_arm") => "pattern",
            (Language::Go, "range_clause" | "short_var_declaration") => "left",
            (Language::Go, "var_spec") | (Language::TypeScript, "variable_declarator") => "name",
            (Language::Python, "assignment" | "for_statement" | "for_in_clause") => "left",
            (Language::Python, "as_pattern") => "alias",
            (Language::TypeScript, "for_in_statement")
                if node.child_by_field_name("kind").is_some() =>
            {
                "left"
            }
            (Language::TypeScript, "catch_clause") => "parameter",
            _ => "",
        };
        if !field.is_empty() {
            let visible = binding_range(body, node, language);
            for pattern in node.children_by_field_name(field, &mut node.walk()) {
                bind(pattern, source, language, &visible, binders);
            }
        }
        let mut cursor = node.walk();
        if cursor.goto_first_child() {
            while cursor.goto_next_sibling() {}
            loop {
                pending.push(cursor.node());
                if !cursor.goto_previous_sibling() {
                    break;
                }
            }
        }
    }
    true
}

fn binding_range(body: Node<'_>, node: Node<'_>, language: Language) -> Range<usize> {
    if language == Language::Python {
        return body.byte_range();
    }
    match node.kind() {
        "match_arm" => return node.byte_range(),
        "catch_clause" => {
            return node
                .child_by_field_name("body")
                .map_or(node.byte_range(), |block| block.byte_range());
        }
        "let_condition" => {
            let mut ancestor = node.parent();
            while let Some(parent) = ancestor {
                let scope = match parent.kind() {
                    "if_expression" => parent.child_by_field_name("consequence"),
                    "while_expression" => parent.child_by_field_name("body"),
                    _ => None,
                };
                if let Some(scope) = scope {
                    return scope.byte_range();
                }
                ancestor = parent.parent();
            }
        }
        "for_expression" | "for_in_statement" | "range_clause" => {
            let loop_node = if node.kind() == "range_clause" {
                node.parent().unwrap_or(node)
            } else {
                node
            };
            if let Some(loop_body) = loop_node.child_by_field_name("body") {
                return loop_body.byte_range();
            }
        }
        _ => {}
    }
    let mut parent = node.parent();
    while let Some(ancestor) = parent {
        match ancestor.kind() {
            "variable_declaration" if language == Language::TypeScript => return body.byte_range(),
            "block" | "statement_block" | "for_statement" | "expression_case" | "default_case" => {
                return node.end_byte()..ancestor.end_byte();
            }
            _ => parent = ancestor.parent(),
        }
    }
    node.end_byte()..body.end_byte()
}

fn literal(node: Node<'_>) -> Option<&'static str> {
    match node.kind() {
        "integer_literal" | "int_literal" | "float_literal" | "imaginary_literal" | "number"
        | "integer" | "float" => Some("number"),
        "char_literal" | "rune_literal" => Some("char"),
        "true" | "false" | "boolean_literal" => Some("boolean"),
        "string_literal" | "interpreted_string_literal" | "raw_string_literal" | "string"
            if !node
                .named_children(&mut node.walk())
                .any(|child| child.kind() == "interpolation") =>
        {
            Some("string")
        }
        _ => None,
    }
}

fn normalize(node: Node<'_>, source: &str, binders: &Binders<'_>, signature: &mut String) {
    if matches!(node.kind(), "comment" | "line_comment" | "block_comment") {
        return;
    }
    let text = code(node, source);
    if let Some(kind) = literal(node) {
        signature.push_str(kind);
        signature.push(';');
    } else if node.child_count() == 0 {
        if node.kind() == "identifier"
            && !is_external_name(node)
            && let Some(index) = binders.resolve(text, node.start_byte())
        {
            let _ = write!(signature, "local{index};");
        } else {
            let _ = write!(signature, "{}:{text};", text.len());
        }
    } else {
        signature.push('(');
        signature.push_str(node.kind());
        signature.push(' ');
        for child in node.children(&mut node.walk()) {
            normalize(child, source, binders, signature);
        }
        signature.push(')');
    }
}

fn is_external_name(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    let field = match parent.kind() {
        "attribute" => "attribute",
        "selector_expression" => "field",
        "member_expression" => "property",
        "scoped_identifier" => return true,
        "macro_invocation" => "macro",
        "pair_pattern" | "pair" => "key",
        _ => return false,
    };
    parent.child_by_field_name(field) == Some(node)
}
