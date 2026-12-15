# Agent Guide

## Repository Structure

Fortitude is a Rust workspace. The main code lives under `crates/`:

- `fortitude/` contains the main CLI and application entry points.
- `fortitude_linter/` contains lint rules, diagnostics, rule tests, and Fortran test fixtures.
- `fortitude_macros/` contains procedural macros used by the workspace.
- `fortitude_sitter/` contains the tree-sitter-based Fortran syntax and AST support.
- `fortitude_workspace/` handles user project configuration via settings files.
- `fortitude_server/` implements the language server.
- `fortitude_dev/` provides repository developer commands, including AST inspection and documentation generation.

User-facing documentation is in `docs/`. Some documentation and metadata are generated; after changes that affect generated content, run `cargo dev generate-all` rather than editing generated output by hand. Python utilities and the Python package are under `scripts/` and `python/`.

For a change, start in the crate that owns the behavior, then inspect its neighboring modules and tests. Rule implementation is generally in `crates/fortitude_linter/src/rules/`; rule fixtures are under `crates/fortitude_linter/resources/test/fixtures/`.

Rule codes are specified in a large match statement in `crates/fortitude_linter/src/rules/mod.rs`. The rules for determining new rule codes and names are described in `CONTRIBUTING.md`.

## Build and Tests

Run commands from the repository root. Build with:

```sh
cargo build --workspace
```

Run the full Rust test suite with:

```sh
cargo test --workspace
```

For a focused change, use the relevant crate or test filter first, then run the workspace suite when practical. The repository also supports `cargo nextest run` in place of `cargo test` if nextest is installed.

Before committing Rust changes, run Clippy and Rust formatting:

```sh
cargo clippy --workspace --all-targets
cargo fmt --all
```

The documentation for rules and options is automatically generated from the Rust code. If you change this, also run:

```sh
cargo dev generate-all
```

Before committing any Python code, run Ruff:

```sh
ruff check
ruff format
```

## Fortran AST Inspection

Do not guess which tree-sitter node kinds are available to the `kinds!` and `kind_ids!` macros. Inspect a representative Fortran source file with:

```sh
cargo dev print-ast path/to/file.f90
```

Add `--cst` to include unnamed nodes, which can be accessed with the `kw!` macro:

```sh
cargo dev print-ast path/to/file.f90 --cst
```

Use the printed tree to confirm node names and structure before writing or changing AST matching logic.

## Insta Snapshots

Tests use Insta snapshots in some areas. Agents may run tests that produce pending snapshot changes. Do not autonomously approve, accept, or commit snapshot updates; report the pending changes and their relevant test context for human review.

## Commit Hygiene

Only create commits when explicitly requested. Ensure tests, clippy, and fmt are passing for all commits.

## External Actions

Do not autonomously open or submit GitHub issues or pull requests. A human must decide whether to create one and handle its submission.
