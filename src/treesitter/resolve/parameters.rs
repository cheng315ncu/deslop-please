//! Bind each untouched argument to its workspace callee and formal parameter.

use std::collections::{HashMap, HashSet};

use crate::model::{ItemKind, Language, Parameter};
use crate::treesitter::summary::{
    ArgumentSlot, CalleeExpr, FileSummary, ItemDecl, ParameterForward, ReceiverExpr,
};

use super::Resolver;
use super::local_types::Scope;

impl Resolver {
    /// Where each parameter is passed on unchanged. A parameter with any hop
    /// that does not bind to a workspace function's parameter has none: the
    /// unknown callee may read it.
    pub(super) fn parameter_forwards(
        &self,
        summaries: &[FileSummary],
    ) -> HashMap<Parameter, Vec<Parameter>> {
        let declarations: HashMap<_, _> = summaries
            .iter()
            .enumerate()
            .flat_map(|(index, summary)| {
                summary.decls.iter().filter_map(move |decl| {
                    Some((self.item_of(index, decl.local_id)?, (index, decl)))
                })
            })
            .collect();
        let mut edges: HashMap<Parameter, Vec<Parameter>> = HashMap::new();
        let mut unbound = HashSet::new();
        for (&id, &(index, decl)) in &declarations {
            let Some(body) = &decl.body_summary else {
                continue;
            };
            if body.parameter_forwards.is_empty() {
                continue;
            }
            let environment = self.local_env(index, decl, id);
            let caller = Caller {
                scope: Scope {
                    module: self.scope_of(index, &decl.scope),
                    env: &environment,
                },
                decl,
            };
            for edge in &body.parameter_forwards {
                if decl.takes_self && edge.parameter == "self" {
                    continue;
                }
                let from = (id, edge.parameter.clone());
                match self.bind(&caller, edge, &declarations, summaries) {
                    Some(to) => edges.entry(from).or_default().push(to),
                    None => {
                        unbound.insert(from);
                    }
                }
            }
        }
        edges.retain(|from, _| !unbound.contains(from));
        for targets in edges.values_mut() {
            targets.sort();
            targets.dedup();
        }
        edges
    }

    /// The function and parameter `edge` passes its argument to.
    fn bind(
        &self,
        caller: &Caller<'_>,
        edge: &ParameterForward,
        declarations: &HashMap<crate::model::ItemId, (usize, &ItemDecl)>,
        summaries: &[FileSummary],
    ) -> Option<Parameter> {
        if let CalleeExpr::Path(path) = &edge.callee
            && let [name] = path.as_slice()
            && (caller
                .decl
                .body_summary
                .as_ref()
                .is_some_and(|body| body.locals.iter().any(|local| local.name == *name))
                || caller.decl.signature.as_ref().is_some_and(|signature| {
                    signature.params.iter().any(|param| param.name == *name)
                }))
        {
            return None;
        }
        let target = self.resolve_callee(caller.scope, &edge.callee)?;
        let &(target_file, target_decl) = declarations.get(&target)?;
        let signature = target_decl.signature.as_ref()?;
        let mut params = signature.params.as_slice();
        let target_language = summaries[target_file].language;
        // Python passes `self` and a class method's `cls` implicitly.
        let implicit = match target_language {
            Language::Go | Language::Python if target_decl.takes_self => Some("self"),
            Language::Python if target_decl.parent_decl.is_some() => Some("cls"),
            _ => None,
        };
        if let Some(implicit) = implicit
            && params.first().is_some_and(|param| param.name == implicit)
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
                ) => self
                    .resolve_path(caller.scope.module, path)
                    .is_some_and(|receiver| self.items[receiver.index()].kind == ItemKind::Type),
                _ => false,
            };
        let param = match &edge.slot {
            ArgumentSlot::Position(position) => position
                .checked_sub(usize::from(receiver_is_explicit))
                .and_then(|position| params.get(position)),
            ArgumentSlot::Keyword(name) => params.iter().find(|param| param.name == *name),
        }?;
        (!param.name.is_empty()).then(|| (target, param.name.clone()))
    }
}

/// The function a forwarded argument is written in.
struct Caller<'a> {
    scope: Scope<'a>,
    decl: &'a ItemDecl,
}
