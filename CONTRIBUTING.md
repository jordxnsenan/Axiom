# Contributing to Axiom

This document describes the development workflow and coding conventions used throughout Axiom. Its purpose is to keep the codebase understandable and maintainable as the project grows.

## Development environment

Axiom uses Rust and Cargo. The required compiler version and additional toolchain components are specified in `rust-toolchain.toml`.

Install Rust through [rustup](https://rustup.rs/) before working on the project. Run `cargo build --workspace` from the repository root to verify that the development environment is working.

## Development workflow

Development is organized around GitHub issues. Each issue should have a defined scope and enough context to explain why the work is necessary.

Create a dedicated branch from `main` before beginning implementation. Branch names should include the corresponding issue number, followed by a short description.

For example:

```text
1-initialize-workspace
2-expression-data-structure
3-mathematical-tokenizer
```

Changes should be implemented incrementally. Keep commits focused on a specific change so that the project's history remains useful when reviewing earlier work or investigating a regression.

Once implementation and testing are complete, open a pull request referencing the associated issue. All automated checks should pass before merging.

## Coding conventions

Readability is a priority throughout the project. Someone unfamiliar with a particular implementation should be able to follow its logic without having to reconstruct the author's reasoning.

- Use descriptive names for variables, functions, types and modules.
- Keep functions focused on a clearly defined responsibility.
- Extract reusable logic where doing so improves readability or reduces duplication.
- Use named constants for values whose meaning would otherwise be unclear.
- Prefer straightforward implementations over unnecessary abstractions.
- Handle invalid input and recoverable errors explicitly.
- Avoid unsafe Rust unless there is a documented reason for introducing it.

Comments should explain decisions or behaviour that may be difficult to infer from the implementation. Mathematical algorithms may require additional explanation, particularly where an implementation depends on a theorem, numerical assumption or specific domain restriction.

Public library interfaces should include appropriate Rust documentation comments.

## Dependencies

Axiom's core mathematical algorithms and neural network implementations will be developed from scratch.

External dependencies may be introduced for supporting functionality such as image decoding, dataset loading or command-line argument parsing. Dependencies should have a clear purpose and be evaluated before being added to the project.

## Testing

New functionality should be accompanied by relevant tests. Mathematical implementations require particular attention to boundary cases, invalid inputs and numerical accuracy.

Unit tests should generally be located alongside the code they exercise. Integration tests belong in the corresponding package's `tests/` directory.

Before committing changes, run the following commands from the workspace root:

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
```

These checks are also performed by the continuous integration workflow.

## Commit messages

Commit messages follow a lightweight Conventional Commits format:

```text
<type>: <description>
```

Common commit types include:

- `feat`: Introduces new functionality.
- `fix`: Corrects an existing problem.
- `refactor`: Changes implementation without intentionally changing behaviour.
- `test`: Adds or modifies tests.
- `docs`: Updates documentation.
- `perf`: Improves performance.
- `ci`: Changes continuous integration.
- `chore`: Covers maintenance and project configuration.

Use concise descriptions that explain what changed.

```text
feat: implement mathematical expression types
fix: correct exponentiation precedence
test: cover invalid tensor dimensions
```

## Documentation

Significant architectural decisions should be recorded in `docs/decisions/`.

Development notes belong in `docs/development-log/`. These notes may include implementation challenges, experimental results, mathematical findings or limitations discovered during development.

Document the reasoning behind consequential decisions while avoiding unnecessary documentation for routine changes. Experimental findings should reflect actual observations and include enough context to be reproduced where applicable.