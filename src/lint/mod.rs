//! The lints. `module-cycle` reads which modules use which, by where code is
//! written; `tangle`, `field-leak` and `shallow-module` read the graph of
//! which things know which, wherever they are written; `wide-directory` and
//! `long-file` read how the files are laid out; `time-in-test` reads which
//! tests use the real clock.

mod clocks;
mod cycles;
mod feature_envy;
mod layout;
mod leaks;
mod shallow;
mod tangles;

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::graph::{Graph, ThingId};
use crate::model::{ItemId, Language, Model, NodeId, NodeKind, Reference, Tree};

/// What a reader can hold in mind at once: seven (Miller, "The Magical Number
/// Seven, Plus or Minus Two", 1956). The members of a tangle cannot be learned
/// one at a time, so a tangle of more than seven is too much anywhere; an
/// interface of up to seven things, each with up to seven functions, is small
/// enough to need no justification. A note or a picture lists no more than
/// this either.
pub const HELD_IN_MIND: usize = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lint {
    ModuleCycle,
    Tangle,
    FieldLeak,
    ShallowModule,
    WideDirectory,
    LongFile,
    TimeInTest,
    FeatureEnvy,
