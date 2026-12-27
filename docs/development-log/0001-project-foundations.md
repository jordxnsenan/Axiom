# Issue #1 — Project foundations

## Objective

Establish the initial development environment and repository structure for Axiom before implementing the mathematical engine.

## Implementation

The project was organized as a virtual Cargo workspace containing an initial command-line package, `axiom-cli`.

The root manifest defines shared package metadata and linting policies. A pinned Rust toolchain was introduced to keep the compiler version consistent between local development and continuous integration.

The repository also contains a GitHub Actions workflow configured to check formatting, linting, tests and compilation across Linux, macOS and Windows.

An integration test was added to execute the compiled CLI and verify that the application starts successfully.

## Technical findings

### Cargo workspaces

A virtual workspace does not require a root package. Its manifest can manage multiple independent packages without containing an application of its own.

Workspace members share a dependency lockfile and build directory. Package metadata and linting policies can also be defined centrally, although individual packages must explicitly inherit the relevant configuration.

This provides a suitable foundation for separating Axiom's mathematical and neural network implementations.

### Toolchain configuration

The `rust-toolchain.toml` file allows the project to specify its required compiler version and development components.

Pinning a version reduces inconsistencies between machines. Compiler upgrades will need to be performed deliberately, with the existing test suite used to check for problems introduced by the upgrade.

### Integration testing

Cargo exposes the path to a compiled executable through the `CARGO_BIN_EXE_<name>` environment variable when building integration tests.

The initial CLI test uses this mechanism to locate and execute Axiom. It avoids assumptions about executable paths and platform-specific file extensions.

### Continuous integration

The CI workflow uses a matrix to validate the project independently on three operating systems.

Although the current application has no platform-specific behaviour, establishing these checks early provides a way to identify portability problems when dependencies and more complex implementations are introduced.

## Development challenges

Rust was initially unavailable in the local development environment. The required toolchain was installed through Rustup before workspace development began.

The local Git repository also had no initial commit. A baseline commit was established on `main` before creating the issue-specific development branch.

## Validation

The workspace is configured to run formatting checks, Clippy, automated tests and compilation checks.

The CLI integration test checks successful process termination and verifies that the program output contains the application name.

Local and cross-platform CI results should be recorded once the checks have been confirmed.

## Next steps

The next stage of development will introduce the mathematical expression library.

An expression representation is required before implementing parsing, symbolic differentiation or integration. Particular attention will be given to recursive data structures, exact arithmetic and how mathematical operations are represented internally.