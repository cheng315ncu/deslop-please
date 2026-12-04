use tree_sitter::Node;

use crate::model::{Language, ParrotComment};

pub(super) fn collect(
    root: Node<'_>,
    source: &str,
    language: Language,
) -> Vec<(usize, ParrotComment)> {
    let mut findings = Vec::new();
    let mut pending = vec![root];
    while let Some(node) = pending.pop() {
        pending.extend(node.named_children(&mut node.walk()));
        if let Some(site) = repeated_statement(node, source, language) {
            findings.push((node.start_byte(), site));
        }
    }
    findings
}

fn repeated_statement(node: Node<'_>, source: &str, language: Language) -> Option<ParrotComment> {
    if !matches!(node.kind(), "line_comment" | "block_comment" | "comment") {
        return None;
    }
    let start = node.start_position();
    let line = source.get(node.start_byte() - start.column..node.start_byte())?;
    if !line.trim().is_empty() {
        return None;
    }
    let raw = code(node, source);
    if ["///", "//!", "/**", "/*!", "#!"]
        .iter()
        .any(|prefix| raw.starts_with(prefix))
    {
        return None;
    }
    let comment = raw
        .strip_prefix("//")
        .or_else(|| raw.strip_prefix('#'))
        .or_else(|| raw.strip_prefix("/*")?.strip_suffix("*/"))?
        .trim();
    if comment.contains([':', '\n']) || is_directive(comment) {
        return None;
    }
    let statement = first_statement(node.next_named_sibling()?, language);
    if statement.start_position().row != start.row + 1 {
        return None;
    }
    let words = words(comment);
    let (action, subjects) = words.split_first()?;
    if subjects.is_empty() || words.len() > 8 {
        return None;
    }
    if matches!(
        statement.kind(),
        "if_statement" | "for_statement" | "while_statement"
    ) {
        return None;
    }
    let actual = code(statement, source);
    if !repeats_action(action, actual, statement, language) {
        return None;
    }
    let code_words = self::words(actual);
    if !subjects.iter().all(|word| {
        matches!(
            word.as_str(),
            "a" | "an" | "the" | "to" | "from" | "and" | "into" | "by"
        ) || code_words.contains(word)
    }) {
        return None;
    }
    Some(ParrotComment {
        owner: owner(node, source),
        text: comment.to_owned(),
        line: (start.row + 1) as u32,
    })
}

/// The statement that `next` starts with. Python and Go parse a comment
/// above the first statement of a body as a sibling of the whole body.
fn first_statement(next: Node<'_>, language: Language) -> Node<'_> {
    let mut statement = next;
    while matches!(language, Language::Python | Language::Go)
        && matches!(statement.kind(), "block" | "statement_list")
        && let Some(first) = statement.named_child(0)
    {
        statement = first;
    }
    statement
}

fn code<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or_default()
}

fn is_directive(comment: &str) -> bool {
    comment.split_whitespace().next().is_some_and(|first| {
        matches!(
            first.to_ascii_lowercase().as_str(),
            "noqa"
                | "nolint"
                | "@ts-ignore"
                | "@ts-expect-error"
                | "fmt"
                | "ruff"
                | "eslint"
                | "prettier"
                | "todo"
                | "fixme"
        )
    })
}

fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    for token in text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
    {
        let mut from = 0;
        let mut previous = None::<char>;
        let mut chars = token.char_indices().peekable();
        while let Some((offset, current)) = chars.next() {
            let boundary = current.is_uppercase()
                && previous.is_some_and(|last| {
                    last.is_lowercase()
                        || last.is_numeric()
                        || chars
                            .peek()
                            .is_some_and(|(_, next)| last.is_uppercase() && next.is_lowercase())
                });
            if boundary {
                words.push(token[from..offset].to_lowercase());
                from = offset;
            }
            previous = Some(current);
        }
        words.push(token[from..].to_lowercase());
    }
    words
}

fn repeats_action(action: &str, text: &str, node: Node<'_>, language: Language) -> bool {
    match action {
        "increment" | "decrement" => {
            let operators = if action == "increment" {
                ["+=", "++"]
            } else {
                ["-=", "--"]
            };
            operators.iter().any(|op| text.contains(op))
        }
        "return" => {
            node.kind() == "return_statement"
                || text.starts_with("return ")
                || language == Language::Rust
                    && node.next_named_sibling().is_none()
                    && node.parent().is_some_and(|parent| {
                        parent.kind() == "block"
                            && parent
                                .parent()
                                .is_some_and(|function| function.kind() == "function_item")
                    })
                    && !text.ends_with(';')
                    && !matches!(node.kind(), "let_declaration" | "function_item")
        }
        "set" | "assign" => {
            let expr = if node.kind() == "expression_statement" {
                node.named_child(0).unwrap_or(node)
            } else {
                node
            };
            matches!(
                expr.kind(),
                "assignment"
                    | "assignment_expression"
                    | "assignment_statement"
                    | "short_var_declaration"
                    | "let_declaration"
                    | "lexical_declaration"
                    | "variable_declaration"
            )
        }
        "append" | "push" | "clear" | "close" => calls(node, text, action),
        _ => false,
    }
}

fn calls(node: Node<'_>, source: &str, action: &str) -> bool {
    let mut pending = vec![node];
    while let Some(call) = pending.pop() {
        pending.extend(call.named_children(&mut call.walk()));
        if matches!(call.kind(), "call" | "call_expression")
            && let Some(function) = call.child_by_field_name("function")
        {
            let from = function.start_byte() - node.start_byte();
            let to = function.end_byte() - node.start_byte();
            if source
                .get(from..to)
                .is_some_and(|part| part.rsplit('.').next() == Some(action))
            {
                return true;
            }
        }
    }
    false
}

fn owner(node: Node<'_>, source: &str) -> String {
    let mut ancestor = node.parent();
    let mut name = Vec::new();
    while let Some(node) = ancestor {
        let part = if node.kind() == "impl_item" {
            node.child_by_field_name("type")
        } else {
            node.child_by_field_name("name")
        };
        if let Some(part) = part {
            name.push(code(part, source));
        }
        ancestor = node.parent();
    }
    name.reverse();
    name.join("::")
}
