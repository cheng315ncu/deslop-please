use std::collections::{HashMap, HashSet};

use crate::model::{ItemId, ItemKind, Language, NodeId};
use crate::treesitter::summary::{ContractKind, FileSummary, ItemDecl, TypeExpr};

use super::Resolver;

#[derive(Default)]
struct TypeFacts<'a> {
    kind: Option<ContractKind>,
    public: bool,
    bases: Vec<ItemId>,
    type_params: &'a [String],
    methods: HashMap<&'a str, &'a ItemDecl>,
}

/// What implements one contract: implementing types, `impl` blocks and values,
/// and whether a blanket or template impl stands for any number of types.
#[derive(Default)]
struct Implementations {
    found: HashSet<ItemId>,
    unbounded: bool,
}

impl Resolver {
    pub(super) fn contract_implementations(
        &self,
        summaries: &[FileSummary],
    ) -> HashMap<ItemId, usize> {
        let mut types = HashMap::<ItemId, TypeFacts<'_>>::new();
        let mut explicit = HashMap::<ItemId, Implementations>::new();
        for (index, summary) in summaries.iter().enumerate() {
            for decl in &summary.decls {
                let Some(item) = self.item_of(index, decl.local_id) else {
                    continue;
                };
                let resolved = &self.items[item.index()];
                match decl.kind {
                    ItemKind::Type => {
                        let facts = types.entry(item).or_default();
                        facts.kind = decl.contract;
                        facts.public = match summary.language {
                            Language::Rust => {
                                decl.contract_public || self.reexported(item, resolved.owner)
                            }
                            Language::Python => decl.contract_public,
                            _ => decl.is_exported,
                        };
                        facts.type_params = &decl.type_params;
                        facts.bases = decl
                            .bases
                            .iter()
                            .filter_map(|ty| self.resolve_type_expr(resolved.owner, ty))
                            .collect();
                    }
                    ItemKind::Function | ItemKind::Constant => {
                        if let Some(parent) = resolved.parent
                            && self.items[parent.index()].kind == ItemKind::Type
                        {
                            if decl.kind == ItemKind::Function && !resolved.trait_impl {
                                types
                                    .entry(parent)
                                    .or_default()
                                    .methods
                                    .insert(&decl.name, decl);
                            }
                        } else {
                            // A value annotated with the contract it implements inline.
                            for contract in decl
                                .bases
                                .iter()
                                .filter_map(|ty| self.resolve_type_expr(resolved.owner, ty))
                            {
                                explicit.entry(contract).or_default().found.insert(item);
                            }
                        }
                    }
                    ItemKind::Impl => {
                        // Each `impl` block is one implementation, whether or not
                        // its target is a workspace type: `impl Weight for u32`,
                        // `impl Rate for &Local` and `impl Convert<u64> for Meters`.
                        if let Some(contract) = decl
                            .impl_trait
                            .as_ref()
                            .and_then(|ty| self.resolve_type_expr(resolved.owner, ty))
                        {
                            let implementations = explicit.entry(contract).or_default();
                            implementations.found.insert(item);
                            implementations.unbounded |= is_blanket(decl);
                        }
                    }
                    _ => {}
                }
            }
        }
        types
            .iter()
            .filter_map(|(&contract, facts)| {
                let kind = facts.kind?;
                let item = &self.items[contract.index()];
                // A contract with no methods (a data shape, a type constraint,
                // an empty interface) abstracts no behavior.
                if facts.public || item.test || facts.methods.is_empty() {
                    return None;
                }
                let language = self
                    .tree
                    .node(item.owner)
                    .language
                    .unwrap_or(Language::Rust);
                if language == Language::Python
                    && kind == ContractKind::Nominal
                    && !facts.methods.values().any(|method| method.abstract_method)
                {
                    return None;
                }
                let Implementations {
                    found: mut implementations,
                    unbounded,
                } = explicit.remove(&contract).unwrap_or_default();
                if unbounded {
                    return None;
                }
                if language != Language::Rust {
                    let go_private_methods = language == Language::Go
                        && facts
                            .methods
                            .keys()
                            .any(|name| !name.chars().next().is_some_and(char::is_uppercase));
                    for (&candidate, implementation) in &types {
                        let candidate_item = &self.items[candidate.index()];
                        if implementation.kind.is_some()
                            || implementation
                                .methods
                                .values()
                                .any(|method| method.abstract_method)
                            || self
                                .tree
                                .node(candidate_item.owner)
                                .language
                                .unwrap_or(Language::Rust)
                                != language
                        {
                            continue;
                        }
                        let same_package =
                            !go_private_methods || item.owner == candidate_item.owner;
                        let nominal = !implementation.bases.is_empty()
                            && implements_base(candidate, contract, facts, &types);
                        if nominal
                            || (kind != ContractKind::Nominal
                                && same_package
                                && structurally_matches(
                                    facts,
                                    &inherited_methods(candidate, &types),
                                    language,
                                ))
                        {
                            implementations.insert(candidate);
                        }
                    }
                }
                if kind == ContractKind::Protocol
                    && !implementations.is_empty()
                    && implementations.iter().all(|id| self.items[id.index()].test)
                {
                    return None;
                }
                Some((contract, implementations.len()))
            })
            .collect()
    }

    /// Whether a module other than `owner` re-exports `item`.
    fn reexported(&self, item: ItemId, owner: NodeId) -> bool {
        self.module_exports
            .iter()
            .any(|(&module, exports)| module != owner && exports.values().any(|&id| id == item))
    }
}

/// Whether an `impl` targets one of its own type parameters (`impl<T> Trait
/// for T`) or a macro template's metavariable, and so covers many types.
fn is_blanket(decl: &ItemDecl) -> bool {
    decl.impl_target.as_ref().is_some_and(
        |target| matches!(target.path.as_slice(), [name] if decl.type_params.contains(name)),
    )
}

/// A type's methods with those it inherits from its bases or, in Go, has
/// promoted from embedded fields; its own come first.
fn inherited_methods<'a>(
    ty: ItemId,
    types: &HashMap<ItemId, TypeFacts<'a>>,
) -> HashMap<&'a str, &'a ItemDecl> {
    let mut methods = HashMap::new();
    let mut todo = vec![ty];
    let mut visited = HashSet::new();
    while let Some(next) = todo.pop() {
        if let Some(facts) = types.get(&next)
            && visited.insert(next)
        {
            for (&name, &method) in &facts.methods {
                methods.entry(name).or_insert(method);
            }
            todo.extend(facts.bases.iter().rev().copied());
        }
    }
    methods
}

fn implements_base(
    candidate: ItemId,
    contract: ItemId,
    required: &TypeFacts<'_>,
    types: &HashMap<ItemId, TypeFacts<'_>>,
) -> bool {
    let mut todo = vec![candidate];
    let mut visited = HashSet::new();
    let mut concrete = HashSet::new();
    while let Some(next) = todo.pop() {
        if let Some(facts) = types.get(&next)
            && visited.insert(next)
        {
            concrete.extend(
                facts
                    .methods
                    .iter()
                    .filter(|(_, method)| !method.abstract_method)
                    .map(|(&name, _)| name),
            );
            todo.extend(facts.bases.iter().copied());
        }
    }
    visited.contains(&contract)
        && required
            .methods
            .iter()
            .all(|(name, method)| !method.abstract_method || concrete.contains(name))
}

fn structurally_matches(
    contract: &TypeFacts<'_>,
    methods: &HashMap<&str, &ItemDecl>,
    language: Language,
) -> bool {
    let params = contract.type_params;
    contract.methods.iter().all(|(name, requirement)| {
        methods.get(name).is_some_and(|provided| {
            if language == Language::TypeScript
                && (!provided.is_exported || requirement.takes_self != provided.takes_self)
            {
                return false;
            }
            let Some(required_sig) = &requirement.signature else {
                return false;
            };
            let Some(provided_sig) = &provided.signature else {
                return false;
            };
            let required: Vec<_> = required_sig
                .params
                .iter()
                .filter(|param| param.name != "self")
                .collect();
            let provided: Vec<_> = provided_sig
                .params
                .iter()
                .filter(|param| param.name != "self")
                .collect();
            // A TypeScript method may take fewer parameters than its contract
            // passes, or more that callers may leave out.
            let arity = if language == Language::TypeScript {
                provided.len() <= required.len()
                    || provided[required.len()..]
                        .iter()
                        .all(|param| param.optional)
            } else {
                provided.len() == required.len()
            };
            arity
                && required.iter().zip(&provided).all(|(required, provided)| {
                    type_matches(required.ty.as_ref(), provided.ty.as_ref(), params)
                })
                && (language == Language::Python
                    || type_matches(
                        required_sig.return_type.as_ref(),
                        provided_sig.return_type.as_ref(),
                        params,
                    ))
        })
    })
}

/// Whether a provided type fits a required one, where a contract's own type
/// parameter (`T` in `Mapper<T>`) fits any type.
fn type_matches(
    required: Option<&TypeExpr>,
    provided: Option<&TypeExpr>,
    params: &[String],
) -> bool {
    match (required, provided) {
        (Some(required), _)
            if required.args.is_empty()
                && matches!(required.path.as_slice(), [name] if params.contains(name)) =>
        {
            true
        }
        (Some(required), Some(provided)) => {
            required.path == provided.path
                && required.is_shared_ref == provided.is_shared_ref
                && required.is_mut_ref == provided.is_mut_ref
                && required.args.len() == provided.args.len()
                && required
                    .args
                    .iter()
                    .zip(&provided.args)
                    .all(|(required, provided)| {
                        type_matches(Some(required), Some(provided), params)
                    })
        }
        (None, None) => true,
        _ => false,
    }
}
