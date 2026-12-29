# Axiom

Axiom is a neuro-symbolic mathematics engine being developed from scratch in Rust. The project explores how neural networks can be combined with symbolic computation to recognize handwritten mathematical expressions and solve integrals.

The intended workflow begins with a handwritten expression supplied through an image or drawing interface. A custom neural network will recognize the mathematical notation, which is then converted into a structured representation that the symbolic mathematics engine can manipulate.

The solver will apply integration techniques and generate intermediate solution steps. Where possible, computed antiderivatives will be verified through symbolic differentiation.

## Project status

Axiom is in early development. The mathematical expression library supports recursive expression trees, structural equality and variable lookup.

The library also provides a standalone `Rational` type for exact arithmetic. Each fraction is reduced to lowest terms with a positive denominator. An operation returns an error if the reduced result exceeds the supported range.

Expressions can currently be constructed through the Rust library interface. Mathematical input parsing and symbolic calculus operations are planned for subsequent stages of development.

The handwriting recognition system has not yet been implemented.

## Architecture

Axiom is organized as a Cargo workspace. Each major component will have its own library package, allowing individual parts of the system to be developed and tested independently.

The planned packages are:

| Package             | Responsibility                                            |
| ------------------- | --------------------------------------------------------- |
| `axiom-cli`         | Command-line interface                                    |
| `axiom-expression`  | Mathematical expression representation and parsing        |
| `axiom-symbolic`    | Symbolic differentiation, integration and simplification  |
| `axiom-tensor`      | Multidimensional data structures and numerical operations |
| `axiom-nn`          | Neural network layers, training and inference             |
| `axiom-recognition` | Handwritten mathematical expression recognition           |

The workspace currently contains `axiom-cli` and `axiom-expression`. Additional packages will be introduced as their functionality is developed.

The tensor and neural network libraries will remain independent of the symbolic mathematics engine so they can be reused in other applications.

## Development roadmap

- [x] Establish the Cargo workspace and initial CLI.
- [x] Configure automated testing and continuous integration.
- [x] Implement mathematical expression data structures.
- [x] Implement exact rational arithmetic.
- [ ] Develop a mathematical expression parser.
- [ ] Implement symbolic differentiation and simplification.
- [ ] Develop the symbolic integration engine.
- [ ] Implement the tensor computation library.
- [ ] Build a neural network training and inference engine.
- [ ] Implement convolutional neural networks.
- [ ] Develop handwritten symbol recognition.
- [ ] Recognize complete mathematical expressions.
- [ ] Investigate neural-guided integration strategies.
- [ ] Develop an interactive application.
- [ ] Evaluate recognition accuracy and mathematical correctness.

## Getting started

### Prerequisites

Install Rust using [rustup](https://rustup.rs/).

The project's Rust toolchain is specified in `rust-toolchain.toml`. Rustup will select the required version when Cargo commands are executed within the repository.

### Build and run

```bash
git clone https://github.com/jordxnsenan/Axiom.git
cd Axiom

cargo build --locked --workspace
cargo run --locked --package axiom-cli
```

The current executable displays the application name and description. Mathematical commands will become available as their corresponding features are implemented.

### Inspect a mathematical expression

The `axiom-expression` package includes an example that constructs the expression $3x^2 + \sin(\theta)$ and displays its internal representation.

```bash
cargo run --locked -p axiom-expression --example inspect_expression -- x theta y
```

The example prints the expression tree and searches for each variable supplied through the command line.

```text
Contains x? true
Contains theta? true
Contains y? false
```

The expression is constructed programmatically using the library's public interface.

```rust
use axiom_expression::Expression;

let square = Expression::power(Expression::variable("x"), Expression::integer(2));
let term = Expression::product(Expression::integer(3), square);
let sine = Expression::sine(Expression::variable("theta"));
let expression = Expression::sum(term, sine);

assert!(expression.contains_variable("x"));
assert!(!expression.contains_variable("y"));
```

The [expression representation decision](docs/decisions/0002-expression-representation.md) explains how these expressions are stored and why their original structure is preserved.

### Run tests

```bash
cargo test --locked --workspace
```
### Verify rational arithmetic

Run the independent comparison with Python 3. No third-party Python packages are required.

```bash
python3 scripts/verify_rationals.py
```

The script checks the Rust implementation against Python's `fractions.Fraction`. It stops at the first mismatch and prints the inputs so you can reproduce it.

The [development log](docs/development-log/0003-rational-arithmetic.md) explains the test cases and the limitations of the comparison.

## Development

Development is tracked through GitHub issues and pull requests. Implementation decisions and findings are recorded throughout the project.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow and coding conventions.

## Documentation

- [Architecture decision records](docs/decisions/)
- [Development logs](docs/development-log/)
