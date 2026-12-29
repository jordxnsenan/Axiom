# ADR-0001: Cargo workspace architecture

**Status:** Accepted

## Context

Axiom will eventually contain a symbolic mathematics engine and a neural network implementation. Although both will be used by the same application, much of their functionality is independent.

For example, a neural network layer has no reason to know how Axiom represents a mathematical expression. Keeping the two implementations separate would also make it possible to reuse the neural network library in another project.

## Decision

Axiom uses a virtual Cargo workspace. Each major component lives in its own package under `crates/`.

The root `Cargo.toml` defines the workspace members and contains configuration that packages can inherit, including the Rust edition and linting rules. Each package maintains its own manifest and declares its dependencies explicitly.

All members share a `Cargo.lock` file and build directory.

The initial workspace contains a single package, `axiom-cli`. New packages will be added as work on their functionality begins.

## Alternatives considered

A single Cargo package with internal modules would have required less configuration. Rust's module system would have been sufficient to organize the initial implementation.

The main reason for choosing a workspace was to make dependencies between components explicit. With separate packages, a dependency on the expression library would need to appear in the consuming package's manifest.

This also makes it straightforward to run tests for an individual component during development.

```bash
cargo test -p axiom-expression
```

## Consequences

Adding a package requires a new manifest and an entry in the workspace configuration. Shared settings also need to be explicitly inherited by each member.

Small features can remain modules within an existing package. A separate package makes sense when the functionality has a distinct responsibility or a reasonable use outside its current component.