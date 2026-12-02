//! Bind each untouched argument to its workspace callee and formal parameter.

use std::collections::HashMap;

use crate::model::{ItemKind, Language, Parameter};
use crate::treesitter::summary::{ArgumentSlot, CalleeExpr, FileSummary, ReceiverExpr};

use super::Resolver;

impl Resolver {
    pub(super) fn parameter_forwards(
        &self,
        summaries: &[FileSummary],
    ) -> HashMap<Parameter, Parameter> {
        let declarations: HashMap<_, _> = summaries
            .iter()
            .enumerate()
            .flat_map(|(index, summary)| {
                summary.decls.iter().filter_map(move |decl| {
                    Some((self.item_of(index, decl.local_id)?, (index, decl)))
                })
            })
            .collect();
        let mut edges = HashMap::new();
        for (&id, &(index, decl)) in &declarations {
            let Some(body) = &decl.body_summary else {
                continue;
            };
            if body.parameter_forwards.is_empty() {
                continue;
            }
            let module = self.scope_of(index, &decl.scope);
            let environment = self.local_env(index, decl, id);
            for edge in &body.parameter_forwards {
                if decl.takes_self && edge.parameter == "self" {
                    continue;
                }
                if let CalleeExpr::Path(path) = &edge.callee
                    && let [name] = path.as_slice()
                    && (body.locals.iter().any(|local| local.name == *name)
                        || decl.signature.as_ref().is_some_and(|signature| {
                            signature.params.iter().any(|param| param.name == *name)
                        }))
                {
                    continue;
                }
                let Some(target) = self.resolve_callee(module, &environment, &edge.callee) else {
                    continue;
                };
                let Some(&(target_file, target_decl)) = declarations.get(&target) else {
                    continue;
                };
                let Some(signature) = &target_decl.signature else {
                    continue;
                };
                let mut params = signature.params.as_slice();
                let target_language = summaries[target_file].language;
                if target_decl.takes_self
                    && matches!(target_language, Language::Go | Language::Python)
                    && params.first().is_some_and(|param| param.name == "self")
                {
                    params = &params[1..];
                }
                let receiver_is_explicit = target_decl.takes_self
                    && match (&edge.callee, target_language) {
                        (CalleeExpr::Path(_), Language::Rust) => true,
                        (
                            CalleeExpr::Method {
                                receiver: ReceiverExpr::Path(path),
                                ..
                            },
                            Language::Go | Language::Python,
                        ) => self.resolve_path(module, path).is_some_and(|receiver| {
                            self.items[receiver.index()].kind == ItemKind::Type
                        }),
                        _ => false,
                    };
                let param = match &edge.slot {
                    ArgumentSlot::Position(position) => position
                        .checked_sub(usize::from(receiver_is_explicit))
                        .and_then(|position| params.get(position)),
                    ArgumentSlot::Keyword(name) => params.iter().find(|param| param.name == *name),
                };
                if let Some(param) = param
                    && !param.name.is_empty()
                {
                    edges.insert((id, edge.parameter.clone()), (target, param.name.clone()));
                }
            }
        }
        edges
    }
}
