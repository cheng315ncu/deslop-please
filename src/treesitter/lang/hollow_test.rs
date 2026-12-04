use std::collections::{HashMap, HashSet};

use tree_sitter::Node;

use crate::model::{CodeSite, Language};
use crate::treesitter::query::{ScopeIndex, node_line};
use crate::treesitter::summary::HollowTests;

mod observe;

use observe::Observations;

pub(super) fn scan(
    root: Node<'_>,
    source: &str,
    language: Language,
    test_file: bool,
    index: &ScopeIndex,
    offset: usize,
    line_offset: u32,
) -> HollowTests {
    let mut bodies = HashMap::new();
    let mut tests = Vec::new();
    let mut local_types = HashSet::new();
    visit(root, &mut |node| {
        if language == Language::TypeScript
            && test_file
            && node.kind() == "call_expression"
            && let Some(test) = js_test(node, source)
        {
            tests.push((node, test.0, test.1));
        }
        if test_file
            && matches!(
                node.kind(),
                "type_spec" | "class_definition" | "class_declaration"
            )
            && let Some(name) = node.child_by_field_name("name")
        {
            local_types.insert(text(name, source));
        }
        let (Some(name), Some(body)) = (
            node.child_by_field_name("name"),
            node.child_by_field_name("body"),
        ) else {
            return;
        };
        let name = text(name, source);
        match (language, node.kind()) {
            (Language::Rust, "function_item") => {
                if index.is_skipped_at(node.start_byte() + offset) {
                    return;
                }
                let attrs = rust_attributes(node, source);
                let registered = attrs.iter().any(|attr| {
                    let path = attr.split('(').next().unwrap_or(attr).trim();
                    matches!(
                        path.rsplit("::").next(),
                        Some("test" | "rstest" | "test_case" | "wasm_bindgen_test")
                    )
                });
                if registered {
                    if !attrs.iter().any(|attr| attr.starts_with("ignore")) {
                        tests.push((node, name, body));
                    }
                } else if test_file || index.is_test_at(node.start_byte() + offset) {
                    bodies.insert(name, body);
                }
            }
            (Language::Go, "function_declaration") => {
                let is_test = name.strip_prefix("Test").is_some_and(|suffix| {
                    suffix
                        .chars()
                        .next()
                        .is_some_and(|first| !first.is_lowercase())
                }) && node
                    .child_by_field_name("parameters")
                    .is_some_and(|params| {
                        children(params).into_iter().any(|param| {
                            param
                                .child_by_field_name("type")
                                .is_some_and(|ty| text(ty, source) == "*testing.T")
                        })
                    });
                if is_test && test_file {
                    tests.push((node, name, body));
                } else {
                    bodies.insert(name, body);
                }
            }
            (Language::Python, "function_definition") => {
                // pytest and unittest both collect functions named `test*`.
                if name.starts_with("test") && test_file {
                    tests.push((node, name, body));
                } else {
                    bodies.insert(name, body);
                }
            }
            (Language::TypeScript, "function_declaration" | "method_definition") => {
                bodies.insert(name, body);
            }
            _ => {}
        }
    });
    let context = Observations {
        source,
        bodies,
        local_types,
        language,
    };
    let mut assertion_helpers: Vec<String> = context
        .bodies
        .iter()
        .filter(|(_, body)| context.asserts_on_parameters(**body))
        .map(|(name, _)| (*name).to_owned())
        .collect();
    assertion_helpers.sort();
    let mut seen = HashMap::new();
    let sites = tests
        .into_iter()
        .filter_map(|(site, name, body)| {
            let named_behavior = language == Language::Rust
                && rust_attributes(site, source)
                    .iter()
                    .any(|attr| attr.starts_with("should_panic"));
            let checked_body = context.checked(body, &patched_parameters(site, body, &context));
            if checked_body.checked || (named_behavior && checked_body.invokes_production) {
                return None;
            }
            let mut key = qualifiers(site, source);
            key.push(name);
            let mut key = key.join("::");
            let repeats = seen.entry(key.clone()).or_insert(0);
            *repeats += 1;
            if *repeats > 1 {
                key = format!("{key}#{}", *repeats);
            }
            let mut deferred: Vec<String> = checked_body
                .deferred
                .iter()
                .map(|name| (*name).to_owned())
                .collect();
            deferred.sort();
            deferred.dedup();
            Some((
                index.module_at(site.start_byte() + offset),
                CodeSite {
                    key,
                    line: node_line(site) + line_offset,
                    reason: "A test has no assertion tied to the behavior it exercises",
                },
                deferred,
            ))
        })
        .collect();
    HollowTests {
        sites,
        assertion_helpers,
    }
}

/// The modules, classes and `describe` suites around a test, outermost first.
fn qualifiers<'s>(site: Node<'_>, source: &'s str) -> Vec<&'s str> {
    let mut names = Vec::new();
    let mut ancestor = site.parent();
    while let Some(node) = ancestor {
        match node.kind() {
            "mod_item" | "class_definition" | "class_declaration" => {
                if let Some(name) = node.child_by_field_name("name") {
                    names.push(text(name, source));
                }
            }
            "call_expression"
                if node
                    .child_by_field_name("function")
                    .is_some_and(|callee| text(callee, source).starts_with("describe")) =>
            {
                if let Some(title) = node
                    .child_by_field_name("arguments")
                    .and_then(|args| children(args).into_iter().next())
                    .filter(|title| matches!(title.kind(), "string" | "template_string"))
                {
                    names.push(text(title, source).trim_matches(['\'', '"', '`']));
                }
            }
            _ => {}
        }
        ancestor = node.parent();
    }
    names.reverse();
    names
}

/// The parameters of a Python test that `@patch` decorators fill with mocks.
fn patched_parameters<'s>(
    site: Node<'_>,
    body: Node<'_>,
    context: &Observations<'_, 's>,
) -> Vec<&'s str> {
    let patched = site
        .parent()
        .filter(|parent| parent.kind() == "decorated_definition")
        .is_some_and(|decorated| {
            children(decorated).into_iter().any(|decorator| {
                decorator.kind() == "decorator" && text(decorator, context.source).contains("patch")
            })
        });
    if context.language != Language::Python || !patched {
        return Vec::new();
    }
    context.parameters(body)
}

fn rust_attributes<'s>(node: Node<'_>, source: &'s str) -> Vec<&'s str> {
    let mut attrs = Vec::new();
    let mut previous = node.prev_named_sibling();
    while let Some(sibling) = previous {
        if sibling.kind() == "attribute_item" {
            let attr = text(sibling, source);
            attrs.push(attr.trim_start_matches("#[").trim_end_matches(']').trim());
        } else if !matches!(sibling.kind(), "line_comment" | "block_comment") {
            break;
        }
        previous = sibling.prev_named_sibling();
    }
    attrs
}

fn js_test<'a, 's>(node: Node<'a>, source: &'s str) -> Option<(&'s str, Node<'a>)> {
    let callee = node.child_by_field_name("function")?;
    // `test.each(table)(title, callback)` registers a test per row.
    let name = if callee.kind() == "call_expression" {
        text(callee.child_by_field_name("function")?, source)
    } else {
        text(callee, source)
    };
    let registers = match name.split_once('.') {
        None => matches!(name, "test" | "it"),
        Some((runner, modifier)) => {
            matches!(runner, "test" | "it")
                && matches!(
                    modifier,
                    "only" | "concurrent" | "each" | "concurrent.each" | "only.each"
                )
                || name == "Deno.test"
        }
    };
    if !registers || (callee.kind() == "call_expression") != name.ends_with("each") {
        return None;
    }
    let args = children(node.child_by_field_name("arguments")?);
    let [title, rest @ .., callback] = args.as_slice() else {
        return None;
    };
    if !matches!(title.kind(), "string" | "template_string")
        || children(*title)
            .iter()
            .any(|part| part.kind() == "template_substitution")
        || !matches!(callback.kind(), "arrow_function" | "function_expression")
        || rest
            .iter()
            .any(|option| text(*option, source).contains("skip: true"))
    {
        return None;
    }
    Some((
        text(*title, source).trim_matches(['\'', '"', '`']),
        callback.child_by_field_name("body")?,
    ))
}

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|child| !child.is_extra())
        .collect()
}

fn text<'s>(node: Node<'_>, source: &'s str) -> &'s str {
    node.utf8_text(source.as_bytes()).unwrap_or_default()
}

fn visit<'a>(root: Node<'a>, f: &mut impl FnMut(Node<'a>)) {
    let mut cursor = root.walk();
    loop {
        if cursor.node().is_named() && !cursor.node().is_extra() {
            f(cursor.node());
        }
        if cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return;
            }
        }
    }
}
