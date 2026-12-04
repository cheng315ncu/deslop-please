use std::collections::HashMap;

use super::{Diagnostic, Lint, Location, Picture, in_scope};
use crate::model::{Model, NodeId};

pub(super) fn check(model: &Model, scope: Option<NodeId>) -> Vec<Diagnostic> {
    let mut diagnostics = Vec::new();
    for file in model.files.iter().filter(|file| !file.test) {
        let mut duplicates = HashMap::new();
        // Number repeated comments in the order they appear in the file.
        let mut comments: Vec<_> = file.parrot_comments.iter().collect();
        comments.sort_by_key(|(_, comment)| comment.line);
        for (owner, comment) in comments {
            if !in_scope(&model.tree, scope, *owner) {
                continue;
            }
            let key = format!("{}:{}:{}", file.path, comment.owner, comment.text);
            let occurrence = duplicates.entry(key.clone()).or_insert(0);
            *occurrence += 1;
            diagnostics.push(Diagnostic {
                lint: Lint::ParrotComment,
                key: format!("{key}:{occurrence}"),
                message: "This comment repeats the following statement".into(),
                location: Some(Location {
                    file: file.path.clone(),
                    line: comment.line,
                }),
                notes: Vec::new(),
                picture: Picture::None,
            });
        }
    }
    diagnostics
}
