# ADR-0001: Cargo workspace architecture

**Status:** Accepted

## Context

Axiom will contain several components with different responsibilities. The symbolic mathematics engine will operate on mathematical expression trees, while the neural network implementation will require its own tensor representation and numerical operations.

These components will eventually be accessed through a common application interface. However, there is no inherent reason for the neural network library to depend on the symbolic mathematics engine.

An appropriate repository structure is needed before these components are introduced.

## Decision

Organize Axiom as a virtual Cargo workspace with separate packages for major components.

The root `Cargo.toml` defines workspace membership, shared package metadata and linting policies. Individual packages are located under `crates/` and maintain their own manifests.

The workspace uses a shared dependency lockfile and build directory.

The initial workspace contains only `axiom-cli`. Additional packages will be introduced when their implementation begins.

## Rationale

A workspace provides a common development environment while allowing individual packages to maintain explicit dependency boundaries.

Separating the mathematical engine from the neural network implementation is particularly useful because the latter may eventually be reused in projects unrelated to symbolic mathematics.

Packages can be tested independently, and their public interfaces define how other parts of the application interact with them.

Shared workspace configuration also reduces the need to maintain compiler settings and linting policies separately for every package.

## Alternative considered

A single Cargo package containing internal modules would have been simpler during the early stages of development. Rust's module system provides sufficient organization for many applications, and this approach would require fewer package manifests.

However, Axiom is expected to contain libraries with substantially different responsibilities. Maintaining them as separate packages provides clearer boundaries and makes future reuse easier.

## Consequences

The workspace introduces some additional configuration when creating new packages. Dependencies between packages must also be declared explicitly.

Care will be needed to avoid circular dependencies and unnecessarily broad public interfaces.

Packages should be introduced when there is a concrete implementation requirement. Creating a separate package for every small component would add complexity without necessarily improving the architecture.