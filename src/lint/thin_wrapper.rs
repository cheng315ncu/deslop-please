use std::collections::BTreeMap;

use crate::model::{ItemId, ItemKind, Language, Model, NodeId};

use super::{Diagnostic, Lint, Location, Picture, in_scope};

pub(super) fn check(model: &Model, scope: Option<NodeId>) -> Vec<Diagnostic> {
    let mut counts = BTreeMap::<ItemId, (usize, usize)>::new();
    for (index, method) in model.items.iter().enumerate() {
        if method.kind != ItemKind::Function
            || method.trait_impl
            || method.overrides
            || method.constructs
            || !method.exported
            || method.test
        {
            continue;
        }
        let Some(owner) = method.parent else {
            continue;
        };
        let ty = &model.items[owner.index()];
        if ty.kind != ItemKind::Type
            || ty.test
            || ty.file.is_some_and(|file| model.files[file.index()].test)
            || model.tree.is_test(ty.owner)
            || !in_scope(&model.tree, scope, ty.owner)
            || (!method.takes_self
                && model.tree.node(ty.owner).language.unwrap_or(Language::Rust) == Language::Rust)
        {
            continue;
        }
        let (all, thin) = counts.entry(owner).or_default();
        *all += 1;
        *thin +=
            usize::from(method.forwards_out || model.wrappers.contains_key(&ItemId::new(index)));
    }
    counts
        .into_iter()
        .filter(|&(_, (all, thin))| all >= 4 && thin >= all - all / 4)
        .filter_map(|(owner, (all, thin))| {
            let ty = &model.items[owner.index()];
            let file = &model.files[ty.file?.index()].path;
            let key = format!("{}::{}", model.tree.display(ty.owner), ty.name);
            Some(Diagnostic {
                lint: Lint::ThinWrapper,
                key,
                message: format!(
                    "`{}` has {thin} of {all} visible methods that only access fields or forward calls",
                    ty.name
                ),
                location: Some(Location {
                    file: file.clone(),
                    line: ty.line?,
                }),
                notes: Vec::new(),
                picture: Picture::Bar {
                    label: "thin methods".into(),
                    length: thin,
                    most: all,
                },
            })
        })
        .collect()
}
