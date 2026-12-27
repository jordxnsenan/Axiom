# Axiom

Axiom is a neuro-symbolic mathematics engine being developed from scratch in Rust. The project explores how neural networks can be combined with symbolic computation to recognize handwritten mathematical expressions and solve integrals.

The intended workflow begins with a handwritten expression supplied through an image or drawing interface. A custom neural network will recognize the mathematical notation, which is then converted into a structured representation that the symbolic mathematics engine can manipulate.

The solver will apply integration techniques and generate intermediate solution steps. Where possible, computed antiderivatives will be verified through symbolic differentiation.

## Project status

Axiom is in early development. The initial Cargo workspace and command-line application have been established. Mathematical computation and handwriting recognition will be introduced incrementally.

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

Currently, only `axiom-cli` has been implemented.

The tensor and neural network libraries will remain independent of the symbolic mathematics engine so they can be reused in other applications.

## Development roadmap

- [x] Establish the Cargo workspace and initial CLI.
- [x] Configure automated testing and continuous integration.
- [ ] Implement mathematical expression data structures.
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

### Run tests

```bash
cargo test --locked --workspace
```

## Development

Development is tracked through GitHub issues and pull requests. Implementation decisions and findings are recorded throughout the project.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow and coding conventions.

## Documentation

- [Architecture decision records](docs/decisions/)
- [Development logs](docs/development-log/)
