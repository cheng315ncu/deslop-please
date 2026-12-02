//! Parameters passed through three or more resolved calls before any local use.

use std::collections::HashSet;

use crate::model::{ItemId, Model, NodeId};

use super::{Diagnostic, Lint, Location, Picture, clickable};

pub(super) fn check(model: &Model, scope: Option<NodeId>) -> Vec<Diagnostic> {
    let site = |id: ItemId| {
        let item = &model.items[id.index()];
        let file = &model.files[item.file?.index()];
        let line = item.line?;
        (!item.test && !file.test && !model.tree.is_test(item.owner)).then(|| Location {
            file: file.path.clone(),
            line,
        })
    };
    let edges: std::collections::HashMap<_, _> = model
        .parameter_forwards
        .iter()
        .filter(|(from, to)| site(from.0).is_some() && site(to.0).is_some())
        .collect();
    let targets: HashSet<_> = edges.values().copied().collect();
    let mut diagnostics = Vec::new();

    for &head in edges.keys().filter(|head| !targets.contains(*head)) {
        let item = &model.items[head.0.index()];
        if scope.is_some_and(|scope| !model.tree.is_within(item.owner, scope)) {
            continue;
        }
        let mut chain = vec![head];
        let mut seen = HashSet::from([head]);
        let mut tail = head;
        while let Some(&next) = edges.get(tail) {
            if !seen.insert(next) {
                break;
            }
            chain.push(next);
            tail = next;
        }
        if chain.len() < 4 || edges.contains_key(tail) {
            continue;
        }
        let name = |id: ItemId| {
            let item = &model.items[id.index()];
            let owner = item.parent.map(|parent| &model.items[parent.index()].name);
            let name = match owner {
                Some(owner) if !item.name.contains("::") => format!("{owner}::{}", item.name),
                _ => item.name.clone(),
            };
            format!("{}::{name}", model.tree.display(item.owner))
        };
        let key = format!("{}#{}", name(head.0), head.1);
        let notes = chain
            .iter()
            .filter_map(|(id, param)| {
                Some(format!(
                    "{}: {} param={param}",
                    clickable(&site(*id)?),
                    name(*id)
                ))
            })
            .collect();
        diagnostics.push(Diagnostic {
            lint: Lint::TrampData,
            key,
            message: format!(
                "{} passes {} unchanged through {} calls",
                name(head.0),
                head.1,
                chain.len() - 1
            ),
            location: site(head.0),
            notes,
            picture: Picture::Bar {
                label: "calls".to_owned(),
                length: chain.len() - 1,
                most: 2,
            },
        });
    }
    diagnostics
}
