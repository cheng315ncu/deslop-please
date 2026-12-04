use crate::model::{CodeSite, Language};
use crate::treesitter::query::{ScopeIndex, node_line};
use crate::treesitter::summary::ModuleScope;
use std::collections::HashMap;
use tree_sitter::Node;

pub(super) fn collect<'a>(
    found: Vec<(Node<'a>, &'static str, &'static str)>,
    source: &str,
    language: Language,
    index: &ScopeIndex,
    offset: usize,
    line_offset: u32,
) -> Vec<(ModuleScope, CodeSite)> {
    let mut repetitions = HashMap::new();
    found
        .into_iter()
        .filter_map(|(site, kind, reason)| {
            let start = site.start_byte() + offset;
            if index.is_test_at(start) || (language == Language::Rust && index.is_skipped_at(start))
            {
                return None;
            }
            let mut names = Vec::new();
            let mut parent = site.parent();
            while let Some(ancestor) = parent {
                if let Some(name) = ancestor
                    .child_by_field_name("name")
                    .filter(|_| is_owner(ancestor))
                {
                    names.push(text(name, source));
                } else if ancestor.kind() == "impl_item"
                    && let Some(ty) = ancestor.child_by_field_name("type")
                {
                    names.push(text(ty, source));
                }
                parent = ancestor.parent();
            }
            names.reverse();
            names.push(kind);
            let key = names.join("::");
            let number = repetitions.entry(key.clone()).or_insert(0);
            *number += 1;
            let key = if *number == 1 {
                key
            } else {
                format!("{key}#{}", *number)
            };
            Some((
                index.module_at(start),
                CodeSite {
                    key,
                    line: node_line(site) + line_offset,
                    reason,
                },
            ))
        })
        .collect()
}

fn is_owner(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "function_item"
            | "mod_item"
            | "function_declaration"
            | "function_definition"
            | "method_declaration"
            | "method_definition"
            | "class_declaration"
            | "class_definition"
    )
}

fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    node.utf8_text(source.as_bytes()).unwrap_or_default()
}
