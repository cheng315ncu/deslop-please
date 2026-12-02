//! Functions whose work is concentrated in a foreign owner.

use std::collections::{HashMap, HashSet};

use crate::model::{ItemId, ItemKind, Model, NodeId};

use super::{Diagnostic, Lint, Location, Picture};

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Owner {
    Type(ItemId),
    Module(NodeId),
}

pub(super) fn check(model: &Model, scope: Option<NodeId>) -> Vec<Diagnostic> {
    let mut uses: HashMap<ItemId, HashSet<ItemId>> = HashMap::new();
    for reference in &model.references {
        if reference.test {
            continue;
        }
        let target = &model.items[reference.item.index()];
        // Names appearing in signatures and imports do not count as work.
        if matches!(
            target.kind,
            ItemKind::Field | ItemKind::Function | ItemKind::Constant | ItemKind::Variant
        ) && let Some(holder) = reference.holder
        {
            uses.entry(holder).or_default().insert(reference.item);
        }
    }

    let mut diagnostics = Vec::new();
    for (function, items) in uses {
        let caller = &model.items[function.index()];
        let (Some(file), Some(line)) = (caller.file, caller.line) else {
            continue;
        };
        let file = &model.files[file.index()];
        if !caller.works
            || caller.test
            || file.test
            || model.tree.is_test(caller.owner)
            || scope.is_some_and(|scope| !model.tree.is_within(caller.owner, scope))
        {
            continue;
        }
        let own = owner(model, function);
        let mut targets: HashMap<Owner, usize> = HashMap::new();
        for &target in &items {
            *targets.entry(owner(model, target)).or_default() += 1;
        }
        if targets.contains_key(&own) {
            continue;
        }
        let Some((&target, &count)) = targets
            .iter()
            .find(|&(_, &count)| count >= 4 && count * 3 >= items.len() * 2)
        else {
            continue;
        };
        let key = function_name(model, function);
        let target = match target {
            Owner::Module(module) => model.tree.display(module),
            Owner::Type(id) => {
                let ty = &model.items[id.index()];
                format!("{}::{}", model.tree.display(ty.owner), ty.name)
            }
        };
        diagnostics.push(Diagnostic {
            lint: Lint::FeatureEnvy,
            key: key.clone(),
            message: format!(
                "{key} uses {count} of {} distinct items from {target}",
                items.len()
            ),
            location: Some(Location {
                file: file.path.clone(),
                line,
            }),
            notes: Vec::new(),
            picture: Picture::Bar {
                label: target,
                length: count,
                most: 3,
            },
        });
    }
    diagnostics
}

fn owner(model: &Model, id: ItemId) -> Owner {
    let item = &model.items[id.index()];
    match item.parent {
        Some(parent) if model.items[parent.index()].kind == ItemKind::Type => Owner::Type(parent),
        _ => Owner::Module(item.owner),
    }
}

fn function_name(model: &Model, id: ItemId) -> String {
    let item = &model.items[id.index()];
    let name = match item.parent {
        Some(parent) if !item.name.contains("::") => {
            format!("{}::{}", model.items[parent.index()].name, item.name)
        }
        _ => item.name.clone(),
    };
    format!("{}::{name}", model.tree.display(item.owner))
}
