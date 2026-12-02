//! Parameters passed through three or more resolved calls before any local use.

use std::collections::{HashMap, HashSet};

use crate::model::{ItemId, Model, NodeId, Parameter};

use super::{Diagnostic, Lint, Location, Picture, clickable};

type Edges<'m> = HashMap<&'m Parameter, Vec<&'m Parameter>>;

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
    let edges: Edges<'_> = model
        .parameter_forwards
        .iter()
        .filter(|(from, _)| site(from.0).is_some())
        .map(|(from, to)| {
            let to: Vec<_> = to.iter().filter(|to| site(to.0).is_some()).collect();
            (from, to)
        })
        .filter(|(_, to)| !to.is_empty())
        .collect();
    let targets: HashSet<_> = edges.values().flatten().copied().collect();
    let mut heads: Vec<_> = edges
        .keys()
        .copied()
        .filter(|head| !targets.contains(head))
        .collect();
    heads.sort();
    let mut longest = HashMap::new();
    let mut diagnostics = Vec::new();

    for head in heads {
        let item = &model.items[head.0.index()];
        if scope.is_some_and(|scope| !model.tree.is_within(item.owner, scope)) {
            continue;
        }
        let chain = longest_path(head, &edges, &mut HashSet::new(), &mut longest);
        if chain.len() < 4 {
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

/// The longest path of forwards from `at`, which starts with `at`. A forward
/// back into the path is a cycle, where the value is never read, so the path
/// ends before it.
fn longest_path<'m>(
    at: &'m Parameter,
    edges: &Edges<'m>,
    on_path: &mut HashSet<&'m Parameter>,
    longest: &mut HashMap<&'m Parameter, Vec<&'m Parameter>>,
) -> Vec<&'m Parameter> {
    if let Some(path) = longest.get(at) {
        return path.clone();
    }
    on_path.insert(at);
    let mut best = Vec::new();
    for &next in edges.get(at).into_iter().flatten() {
        if on_path.contains(next) {
            continue;
        }
        let path = longest_path(next, edges, on_path, longest);
        if path.len() > best.len() {
            best = path;
        }
    }
    on_path.remove(at);
    let path: Vec<_> = std::iter::once(at).chain(best).collect();
    longest.insert(at, path.clone());
    path
}
