# Twelve proposed structural lints for deslop-please

Each rule below is a separate upstream contribution. The [corpus guide](tests/fixtures/slop_corpus/README.md) indexes the Rust, Go, Python and TypeScript/JavaScript examples, including the harder depot cases. Use those examples to test the proposed cutoffs. Include the closest passing and failing examples in each PR so maintainers can judge the policy alongside the implementation.

## Branches and parallel work

Start each rule in its own worktree from the upstream default branch (`origin/main` in this checkout). The corpus lives on `slop-corpus`. Keep a checkout of it available as external test input. Each rule PR carries a small standalone regression fixture that runs in upstream CI, even if upstream accepts neither the full corpus nor any other rule.

| Agent assignment | Deliverable | Can start when |
| --- | --- | --- |
| Corpus maintainer | A tests-only PR with the runnable corpus and its marker guide. Demonstrate that the existing six lints stay clean and the four language runtime suites pass. | Immediately |
| Rule implementer, one per row below | One working CLI diagnostic, its extraction and resolution changes, focused tests, SARIF registration and a README example. | Immediately, from the same upstream revision |
| Corpus verifier | A separate test PR for marker parsing and matching. Test the matcher with synthetic reports, then check the existing lints on the corpus. Activate proposed rule assertions individually as their implementations land. | Develop alongside the corpus PR. The corpus must be available before this test PR merges. |
| Independent reviewer, one per ready rule | Run the candidate binary against the corpus checkout, inspect misses and unexpected findings, and rerun the focused tests on the rebased PR. | As soon as that rule produces a binary |

With a small agent pool, start workers on different data, for example chains, comments and clones. Two agents working on the error rules can develop independently, but should agree on how to classify a handler before editing the same frontend. A handler that discards an error belongs to `swallowed-error`; one that substitutes data belongs to `silent-fallback`.

Each rule owner edits only the frontend facts their rule consumes. Reuse `FileSummary`, the resolver, `Model` and the graph where they already carry the evidence. Keep language syntax in the frontend and diagnostic policy in the lint. Typical shared edits are the enum, name parser and dispatcher in `src/lint/mod.rs`, the rule list in `src/format/sarif.rs`, and the README. Keep those hunks small. After a sibling PR merges, rebase, reuse any equivalent facts and rerun that rule's checks. A shared extraction change that proves necessary for two PRs can land with the first consumer. The other PR should identify that dependency explicitly if it adopts the change.

## Rule assignments and acceptance cases

Each row covers all four corpus frontends. The unit of review is the rule from source input to CLI output. Resolve ambiguous calls conservatively and add a regression for the closest clean control. Use production declarations for findings except where the rule explicitly examines tests.

| Rule | Implementation and positive case | Control that must stay clean |
| --- | --- | --- |
| `pass-through-chain` | Follow resolved forwarders to a working function. Report once at the head of a maximal chain of at least two forwarders and identify every hop. Cover free functions and delegation through receiver fields. | A single forwarder or a guard that does work before delegating. Terminate traversal on cycles. |
| `thin-wrapper` | Count externally visible non-constructor, non-trait-implementation methods on a type. Report at least four methods when at least 75% are accessors or forwarders. Include property getters. | Three accessors alone, or three accessors among five methods. |
| `junk-drawer` | Find modules with more than seven externally used entities and at least two consumer modules. Connect all local entities by undirected use edges, including type references. As an initial cutoff, require at least eight components containing externally used entities. | Nine geometry entities joined through a shared point type form one component. A single edge between two of nine unrelated helpers still leaves eight. |
| `feature-envy` | Find a working function with zero uses of its own type (method) or module (free function). Require at least four distinct items from one foreign type or module and at least two thirds of distinct foreign items from that target. | A method using its own state, or a coordinator spreading calls across targets. Count repeated uses of one member once. |
| `speculative-abstraction` | Report an internal contract with zero or one concrete implementation. Resolve generic contracts, explicit implementations and supported structural matches. Count production and test implementations. | Two implementations including a test double. Preserve the corpus's provisional public-API and Python Protocol/mock exemptions and flag them for upstream policy review. |
| `swallowed-error` | Identify a discarded fallible result or an empty, logging-only or continue-only handler. Cover Rust discarded Results, Go blank error positions, Python suppression and JS catch callbacks. | Error propagation, wrapping with cause, and a narrow not-found branch that propagates other errors. Require evidence that a discarded value represents an error. |
| `silent-fallback` | Identify a broad error path returning literal or empty data. Include Result-to-Option conversion followed by a default and promise rejection callbacks returning empty collections. | Ordinary missing-key defaults, Option lookups, and predicates that intentionally map a specific error to false. |
| `tramp-data` | Track a parameter passed untouched along at least three resolved call edges. Match the callee's parameter by position or keyword and report the chain head and parameter. Other arguments may change. | Two edges, a read of the parameter in the middle, or an unresolved hop. Guard against cycles. |
| `boolean-trap` | Report at least three positional boolean parameters or at least eight non-receiver parameters. Cover constructors, boolean defaults, optional TS flags and Go grouped declarations. | Two flags, exactly seven non-receiver parameters, a single options object and three keyword-only flags. |
| `parrot-comment` | Compare an adjacent short comment with the identifiers and action of its statement. Split compound identifiers and recognize actions such as increment, append and return. | A comment sharing identifiers but explaining ordering or a business constraint. Skip directives, documentation and corpus markers. |
| `hollow-test` | Identify tests with no meaningful assertion, a tautology, or assertions exercising only local data or a directly invoked mock. Follow test helpers when checking for production calls and assertions. | Table-driven checks, expected errors, a helper that verifies production behavior, and mock assertions after production code uses the mock. |
| `structural-clone` | Group same-language functions in different files with identical normalized bodies and more than 20 code lines each. Normalize local binders and literals, preserve operators, control flow and external names, and compare normalized bodies before reporting a hash match. | A near match with different control flow, or identical short helpers. Ignore comments and blank lines. Report every group member once. |

## Verify a rule in isolation

1. Add a focused CLI regression using the fixture and variant conventions in `tests/end_to_end.rs`. Assert the rule name, key and location, one positive case and one nearby clean control. Show that a real fix removes the finding and an unrelated edit preserves its allowlist key. Keep group keys independent of traversal order.
2. Build the candidate with `cargo build --release --locked`. From the separate corpus checkout's `tests/fixtures/slop_corpus/` directory, run the candidate binary by absolute path with `--json`. A findings exit is expected. Filter by rule for marker comparison, and separately check that the original six rules still have zero findings. Repeat with an empty `PATH` to exercise toolchain-free analysis. Run the focused standalone regression even when the corpus matcher is available.
3. Compare base and depot results for every frontend. Match `expect:` and `clean:` to the following declaration, handler or statement, skipping stacked markers and attributes. A handler inside a marked function must belong to that function. Match `parrot-comment` to the next comment and `junk-drawer` to the enclosing module. Check `param` and `arity` metadata where present. For chains, match all marked members to one finding. For clones, require all anchors with the same `group` to identify the same finding. Inspect unmarked findings as well as missing positives and violated controls.
4. Exercise scoped output, stable allowlist behavior, text, JSON and SARIF through the CLI. Run the repository checks below on the rebased branch. Compare failures and self-lint findings with the same upstream base before attributing a regression. Resolve new findings before submission.
5. In the PR, record the base revision, commands, per-language results, a sample diagnostic and the nearest clean control. Explain any unresolved syntax or policy decision. A verifier should be able to reproduce the result using only this PR and the named corpus revision.

```sh
cargo fmt --check
cargo clippy --release --all-targets --locked -- -D warnings
cargo test --locked --test end_to_end
cargo test --release --locked
cargo run --release --locked
```

When changing corpus programs, run the four runtime commands in the corpus guide from the fixture root. When multiple rules have landed, run the marker suite for every accepted rule together. Check overlapping cases such as an error handler and a fallback for duplicate diagnostics, and confirm previously accepted rules still match their controls.
