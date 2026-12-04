use crate::model::{Model, NodeId};

use super::{Diagnostic, Lint, Location, Picture, in_scope};

pub(super) fn check(model: &Model, scope: Option<NodeId>) -> impl Iterator<Item = Diagnostic> + '_ {
    model
        .swallowed_error_sites
        .iter()
        .filter(move |(_, module, _)| in_scope(&model.tree, scope, *module))
        .map(|(file, _, site)| {
            let path = &model.files[file.index()].path;
            Diagnostic {
                lint: Lint::SwallowedError,
                key: format!("{path}::{}", site.key),
                message: site.reason.to_owned(),
                location: Some(Location {
                    file: path.clone(),
                    line: site.line,
                }),
                notes: Vec::new(),
                picture: Picture::None,
            }
        })
}
