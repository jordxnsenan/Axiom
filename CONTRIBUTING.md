# Contributing to Axiom

Axiom is an ongoing project that I'm using to explore symbolic mathematics and neural network implementation in Rust.

I keep development organized around GitHub issues so that it's possible to trace an implementation back to the problem it was intended to solve. This document describes the conventions I use when working on the repository.

## Development environment

Install Rust through [rustup](https://rustup.rs/). The compiler version and required development components are specified in `rust-toolchain.toml`.

After cloning the repository, run the following command from the workspace root to check that the project builds.

```bash
cargo build --locked --workspace
```

Python 3 is required to run the independent rational arithmetic verification script. The script uses the standard library, so there are no additional Python packages to install.

## Working on an issue

Start by creating a GitHub issue that describes the problem and what a completed implementation should be capable of doing.

For mathematical algorithms, include an example whenever it helps clarify the expected behaviour. Consider any restrictions on the input and how the implementation should respond when those restrictions are violated.

An issue involving rational arithmetic, for example, should specify what happens when a denominator is zero or when a calculation exceeds the supported integer range.

The issue should contain enough information to determine whether the implementation is complete.

### Branches

Create a separate branch from an up-to-date copy of `main`.

```bash
git switch main
git pull --ff-only origin main
```

Use the issue number followed by a short description of the work.

```text
<issue-number>-<description>
```

For example, a branch for issue #12 involving mathematical tokenization could be created with:

```bash
git switch -c 12-mathematical-tokenizer
```

Keep unrelated changes on separate branches. If an implementation reveals a larger problem outside the original scope, open another issue for it.

### Commits

Commit changes when they form a meaningful piece of work that can be reviewed independently.

A single issue may involve several commits. For example, implementing a mathematical algorithm and developing an independent verification script are reasonable points at which to separate the work.

Before committing, review the changes that have been staged.

```bash
git diff --cached
git diff --cached --check
```

Commit messages follow a lightweight Conventional Commits format.

```text
<type>: <description>
```

| Type       | When to use it                                          |
| :--------- | :------------------------------------------------------ |
| `feat`     | Introduce new functionality                             |
| `fix`      | Correct unintended behaviour                            |
| `refactor` | Change an implementation while preserving its behaviour |
| `test`     | Add tests or improve existing coverage                  |
| `docs`     | Update documentation                                    |
| `perf`     | Improve runtime performance or memory usage             |
| `ci`       | Modify continuous integration                           |
| `chore`    | Maintain project configuration or development tools     |

The subject should describe what changed. A longer explanation can go in the commit body when the reasoning would be useful to someone reviewing the history.

```text
feat: implement exact rational arithmetic
```

```text
fix: check for integer overflow after reducing fractions

A numerator can exceed the i64 range during addition even when
the reduced result fits. Perform the intermediate calculation
using i128 and check the reduced components before storing them.
```

Avoid combining unrelated changes simply because they were made during the same development session.

### Pull requests

Open a pull request against `main` once the issue's acceptance criteria have been met.

Explain what changed and how the implementation was tested. Include any limitations that affect how the new functionality can be used.

Reference the associated issue using GitHub's closing syntax.

```text
Closes #12
```

Review the complete diff and confirm that the automated checks pass before merging.

## Coding conventions

Most of Axiom's implementation will involve mathematical algorithms. It should be possible to follow the code without having to reconstruct the entire calculation from the surrounding context.

### Naming

Use descriptive names that explain the role of a value or operation.

For example, when calculating a common denominator, the following names make it clear how each value is used.

```rust
let divisor = greatest_common_divisor(left_denominator, right_denominator);

let left_scale = right_denominator / divisor;
let right_scale = left_denominator / divisor;
```

Short mathematical names are appropriate when their meaning is established by a formula or a small, well-defined scope. A function spanning several calculations generally benefits from more descriptive names.

Use named constants when a numerical value has a specific meaning that would otherwise be unclear.

### Functions and modules

Keep functions focused on a particular responsibility. If part of a calculation has a useful name of its own, consider extracting it into a helper function.

For example, rational addition and subtraction both require a common denominator. The `with_common_denominator` helper handles the shared calculation so that both operations use the same implementation.

Keep closely related functionality together. Introduce a separate module when it makes the existing code easier to navigate or gives a component a clearer public interface.

Avoid adding abstractions for hypothetical future implementations. It is usually easier to identify a useful abstraction once there are several concrete uses for it.

### Error handling

Use `Result` for operations that can fail in a way the caller may need to handle.

Mathematical errors should describe the reason the operation failed. Constructing a fraction with a zero denominator and dividing by a fraction with a value of zero are different operations, even though both involve zero.

```rust
pub enum RationalError {
    ZeroDenominator,
    DivisionByZero,
    Overflow,
}
```

Avoid using `unwrap()` for recoverable errors in library code. It is appropriate in tests when a successful result is part of what the test expects.

The workspace denies unsafe Rust through its shared lint configuration. Any proposal to change this policy should explain why the existing implementation is insufficient and how the relevant safety conditions would be maintained.

### Comments and documentation

Use comments to explain reasoning that would be difficult to determine from the code alone.

For example, a conversion from `i64` to `i128` is straightforward to read. The reason a particular calculation is guaranteed to fit within an `i128` may require a mathematical explanation.

Public types and functions should include Rust documentation comments. Document any restrictions on their inputs and the circumstances under which they return an error.

Include executable examples when they make the interface easier to understand. Cargo runs these examples as documentation tests.

## Dependencies

The mathematical algorithms and neural network implementations are central to the project. I intend to develop these from scratch.

External libraries are appropriate for supporting functionality such as decoding image files or loading datasets.

Before introducing a dependency, consider how much code it would replace and whether its responsibilities overlap with something the project aims to implement.

Existing libraries can also be useful as independent references during testing. Axiom's rational arithmetic verification script uses Python's `fractions.Fraction` for this purpose without introducing a numerical dependency into the Rust implementation.

## Testing

New functionality should include tests that demonstrate its intended behaviour.

Place unit tests alongside the implementation when they need access to internal functions. Tests that exercise a package through its public interface belong in that package's `tests/` directory.

When fixing a bug, add a test that reproduces the original failure whenever possible.

### Testing mathematical algorithms

Include ordinary inputs alongside cases that exercise the limits of the implementation.

A useful arithmetic test might check whether two reciprocal fractions multiply to one. Another might verify that an intermediate calculation can exceed the storage range without incorrectly rejecting a valid final result.

Mathematical identities can help test a larger collection of inputs without manually calculating an expected answer for every case.

Where practical, compare results against an independent implementation. Building the expected result using the same algorithm as the code under test can allow an error to go unnoticed.

For randomized tests or experiments, record the seed and any parameters needed to reproduce a failure.

### Workspace checks

Run the following commands from the repository root before committing code.

```bash
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --workspace
```

To run the tests for an individual package during development:

```bash
cargo test --locked -p axiom-expression
```

When changing rational arithmetic, also run the independent verification script.

```bash
python3 scripts/verify_rationals.py
```

### Continuous integration

GitHub Actions runs the workspace checks automatically. The operating systems included in each run depend on what triggered the workflow.

| Event                         | Linux | Windows | macOS |
| :---------------------------- | :---: | :-----: | :---: |
| Push to a development branch  |  Yes  |   Yes   |  No   |
| Pull request targeting `main` |  Yes  |   Yes   |  Yes  |
| Push to `main`                |  Yes  |   Yes   |  Yes  |
| Tag push                      |  Yes  |   Yes   |  Yes  |

The Linux job also runs the rational arithmetic verification script.

A newer push to the same branch cancels any earlier run that is still in progress. There is no need to restart a cancelled run if a more recent commit is already being checked.

GitHub occasionally fails to assign a hosted macOS runner. If a job is cancelled before any of its steps begin, check the workflow annotations for a runner allocation error. Affected jobs can be rerun from the Actions tab without pushing another commit.

If a validation step fails after the runner starts, review its output and investigate the failure before merging.

## Project documentation

### Architecture decisions

Record significant design decisions in `docs/decisions/`.

An architecture decision record should explain the problem that led to the decision and why the chosen approach was appropriate at the time. Include alternatives that received serious consideration and any limitations the decision introduces.

If a later implementation changes an earlier decision, preserve the original reasoning and reference it from the new record.

### Development logs

Keep development notes in `docs/development-log/`.

I use these entries to record what I learned while implementing a feature, particularly when the solution was less obvious than the final code suggests.

Useful subjects include unexpected behaviour, mathematical reasoning and problems discovered during testing. Routine changes rarely need a separate entry.

When recording an experiment, explain how the inputs were selected and include enough information for someone else to reproduce the results. Distinguish between behaviour that was observed during testing and conclusions that still need to be investigated.

### File naming

Use a four-digit sequence number followed by a short description.

```text
docs/decisions/0002-expression-representation.md
docs/development-log/0003-rational-arithmetic.md
```

Each directory maintains its own sequence. The number in the filename is independent of the corresponding GitHub issue number.