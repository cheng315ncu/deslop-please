# Repository Guidelines

## Project Structure

Deslop-please is a Rust CLI that checks code structure. `src/main.rs` handles command-line arguments and dispatch. The Tree-sitter frontends in `src/treesitter/lang/` cover Rust, TypeScript/JavaScript, Go, and Python. The shared model lives in `src/model.rs`, graph algorithms in `src/graph/`, structural rules in `src/lint/`, and report renderers in `src/format/`. End-to-end tests live under `tests/`. README diagrams and their generation script live in `docs/`.

## Build, Test, and Development

Run these commands from the repository root. If you use Nix, `nix develop` provides the Rust toolchain pinned in CI.

- `cargo build --locked` builds the CLI using the checked-in lockfile.
- `cargo run --release --locked` runs the structural checks on this repository, as CI does.
- `cargo fmt --check` checks formatting. Run `cargo fmt` to apply it.
- `cargo clippy --release --all-targets --locked -- -D warnings` runs the CI lint check.
- `cargo test --release --locked` runs the full test suite.

## Coding Style and Naming

Use Rust 2024 edition conventions and rustfmt's four-space indentation. Use `snake_case` for functions and modules and `UpperCamelCase` for types. Keep language-specific parsing in the relevant frontend and shared rules in `src/lint/`. When the structural checker reports a problem, examine module responsibilities and interfaces before moving code.

## Testing

Use Rust's built-in `#[test]` harness. Put unit tests in the relevant module and give each test a descriptive behavior name, such as `clean_workspace_exits_zero`. For CLI or diagnostic regressions, use `tests/end_to_end.rs`. Add base projects under `tests/fixtures/<family>/` and variants under `tests/variants/<family>/<variant>/`, including only the changed files in each variant. Run the CLI suite with `cargo test --locked --test end_to_end`.

## Commits and Pull Requests

Use a short, descriptive subject such as “Add Go and Python frontends.” A focused prefix like `test:` or `docs:` also fits the history. In the PR, explain the behavior change, list the checks you ran, and link any related issue. Include sample CLI output when diagnostics or output formats change.
