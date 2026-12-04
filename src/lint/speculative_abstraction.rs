use crate::model::{Model, NodeId};

use super::{Diagnostic, Lint, Location, Picture, in_scope};

pub(super) fn check(model: &Model, scope: Option<NodeId>) -> Vec<Diagnostic> {
    model
        .contract_implementations
        .iter()
        .filter_map(|(&contract, &count)| {
            let item = &model.items[contract.index()];
            if count >= 2 || !in_scope(&model.tree, scope, item.owner) {
                return None;
            }
            let file = &model.files[item.file?.index()].path;
            Some(Diagnostic {
                lint: Lint::SpeculativeAbstraction,
                key: format!("{}::{}", model.tree.display(item.owner), item.name),
                message: format!(
                    "internal contract `{}` has fewer than two concrete implementations (found {count})",
                    item.name
                ),
                location: Some(Location {
                    file: file.clone(),
                    line: item.line?,
                }),
                notes: Vec::new(),
                picture: Picture::Bar {
                    label: "concrete implementations".into(),
                    length: count,
                    most: 2,
                },
            })
        })
        .collect()
}
