# Project foundations

[Issue #1](https://github.com/jordxnsenan/Axiom/issues/1)

I started by setting up the development environment and deciding how to organize the repository. I wanted to be able to work on the mathematical engine independently of the application that would eventually use it.

The first implementation was a small command-line application called `axiom-cli`. Its only responsibility at this stage was to start successfully and display some information about the project.

## Setting up the workspace

I initially had to install Rust through rustup because the compiler was unavailable on my machine. The repository also needed an initial commit on `main` before I could create the first development branch.

I chose a virtual Cargo workspace so that the root of the repository could manage multiple packages without containing an application of its own.

One detail I learned while configuring the workspace was that defining a setting in the root manifest does not automatically apply it to every package. Each member needs to opt into the shared configuration.

For example, the CLI inherits its package version and Rust edition through its own `Cargo.toml`.

```toml
[package]
name = "axiom-cli"
version.workspace = true
edition.workspace = true
```

The same applies to the workspace linting rules.

```toml
[lints]
workspace = true
```

I recorded the reasoning behind the repository structure in the [Cargo workspace decision](../decisions/0001-cargo-workspace.md).

## Keeping the development environment consistent

I added a `rust-toolchain.toml` file to specify the Rust version used by the project. It also includes the formatting and linting tools required by the development workflow.

This means that a compiler upgrade will involve changing the version in the repository and running the existing tests against it. It also removes one source of differences between my local environment and GitHub Actions.

## Testing the command-line application

The first integration test runs the compiled application and checks that it exits successfully with the application name in its output.

I originally needed a way to locate the executable without making assumptions about the build directory or the operating system.

Cargo provides an environment variable named `CARGO_BIN_EXE_<name>` when compiling integration tests. The test can use this to locate the executable directly.

```rust
env!("CARGO_BIN_EXE_axiom")
```

This also avoids having to account for the `.exe` extension on Windows.

## Continuous integration

I configured GitHub Actions to run the workspace checks on Linux, macOS and Windows.

Each environment runs the following commands.

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
```

The `--locked` flag prevents Cargo from changing the dependency lockfile during validation.

With the workspace in place, I could start working on how Axiom would represent mathematical expressions internally.