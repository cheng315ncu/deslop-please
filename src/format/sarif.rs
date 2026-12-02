//! SARIF v2.1.0 diagnostic formatting for CI and static analysis aggregators
//! (GitHub Code Scanning, SonarQube, reviewdog, etc.).

use std::fmt::Write as _;

use serde_json::{Value, json};

use crate::TOOL;
use crate::lint::{Diagnostic, Lint, Location, Picture};

const SCHEMA: &str = "https://json.schemastore.org/sarif-2.1.0.json";
const VERSION: &str = "2.1.0";

const ALL_LINTS: [Lint; 8] = [
    Lint::ModuleCycle,
    Lint::Tangle,
    Lint::FieldLeak,
    Lint::ShallowModule,
    Lint::WideDirectory,
    Lint::LongFile,
    Lint::TimeInTest,
    Lint::FeatureEnvy,
