# Axiom

Axiom is a project I'm building in Rust to recognize handwritten mathematical expressions and solve integrals. I'm implementing the symbolic mathematics engine and the neural network from scratch.

The goal is to be able to write an integral by hand, give Axiom an image of it and follow the steps it takes to reach a solution.

For example, given an image containing

$$
\int 2x^8 \, dx
$$

Axiom would recognize the mathematical notation and construct an expression tree. The integration engine could then apply the power rule to obtain

$$
\frac{2}{9}x^9 + C.
$$

Where possible, I want Axiom to verify its own answers by differentiating the result and comparing it with the original integrand.

## Current progress

I'm working on the mathematical engine first. This allows me to develop and test the integration algorithms independently of the handwriting recognition system.

The `axiom-expression` library currently supports recursive expression trees containing integer constants, named variables, arithmetic operations, exponentiation and sine. Expressions preserve their original grouping and operand order.

I also implemented a standalone `Rational` type to handle fractional coefficients exactly. Arithmetic operations return an error if the reduced result exceeds the range of a signed 64-bit numerator or denominator.

Expressions are currently constructed through the Rust interface. The parser and symbolic integration algorithms are still in development. Work on handwriting recognition has yet to begin.

## Getting started

Install Rust through [rustup](https://rustup.rs/). The repository includes a `rust-toolchain.toml` file that specifies the compiler version and development tools used by the project.

Clone the repository and build the workspace.

```bash
git clone https://github.com/jordxnsenan/Axiom.git
cd Axiom

cargo build --locked --workspace
```

To run the command-line application:

```bash
cargo run --locked -p axiom-cli
```

The executable currently displays the project name and description. The mathematical examples below demonstrate what the library can do at this stage.

## Working with mathematical expressions

The following example constructs the expression

$$
3x^2 + \sin(\theta).
$$

```rust
use axiom_expression::Expression;

let square = Expression::power(Expression::variable("x"), Expression::integer(2));
let term = Expression::product(Expression::integer(3), square);
let sine = Expression::sine(Expression::variable("theta"));

let expression = Expression::sum(term, sine);

assert!(expression.contains_variable("x"));
assert!(expression.contains_variable("theta"));
assert!(!expression.contains_variable("y"));
```

You can inspect the resulting tree by running the example included in the expression library.

```bash
cargo run --locked -p axiom-expression --example inspect_expression -- x theta y
```

The example prints the internal representation followed by the search results for each variable supplied on the command line.

```text
Contains x? true
Contains theta? true
Contains y? false
```

Variable lookup examines the original expression without simplifying it. For example, searching for `x` in `x - x` returns `true`, even though the expression simplifies to zero.

The [expression representation decision](docs/decisions/0002-expression-representation.md) explains why the library preserves these distinctions.

## Exact rational arithmetic

Fractional coefficients appear frequently in symbolic integration. Using floating-point arithmetic would introduce rounding errors into calculations that could otherwise remain exact.

The `Rational` type stores fractions in their lowest terms with a positive denominator.

```rust
use axiom_expression::Rational;

fn main() -> Result<(), axiom_expression::RationalError> {
    let left = Rational::new(1, 3)?;
    let right = Rational::new(1, 6)?;

    let sum = left.checked_add(right)?;

    assert_eq!(sum, Rational::new(1, 2)?);
    assert_eq!(Rational::new(6, 8)?, Rational::new(3, 4)?);

    Ok(())
}
```

Intermediate calculations use signed 128-bit integers. This allows a fraction to be reduced before checking whether its numerator and denominator fit within the storage limits.

The rational arithmetic implementation is currently separate from the expression tree.

## Testing

Run the Rust test suite from the repository root.

```bash
cargo test --locked --workspace
```

### Independent arithmetic verification

I wrote a Python script to compare the rational arithmetic implementation against Python's `fractions.Fraction` module.

The reference implementation uses arbitrary-precision integers, which makes it particularly useful for checking calculations near the limits of Rust's fixed-width integer types.

```bash
python3 scripts/verify_rationals.py
```

The script requires Python 3 and uses only the standard library.

The initial verification run produced the following results.

| Outcome                  | Comparisons |
| :----------------------- | ----------: |
| Exact result             |      95,201 |
| Overflow after reduction |      39,789 |
| Division by zero         |       1,694 |
| Zero denominator         |         205 |
| **Total**                | **136,889** |

All comparisons agreed with the reference implementation.

The [rational arithmetic development log](docs/development-log/0003-rational-arithmetic.md) describes how I selected the inputs and established the bounds for intermediate calculations.

GitHub Actions runs the Rust workspace checks on Linux, macOS and Windows. The independent arithmetic comparison also runs as part of the Linux job.

## Project structure

Axiom uses a Cargo workspace. The command-line application and expression library are the first two packages in the repository.

The remaining packages will be added as their implementations begin.

| Package             | Purpose                                                | Status         |
| :------------------ | :----------------------------------------------------- | :------------- |
| `axiom-cli`         | Command-line interface                                 | In development |
| `axiom-expression`  | Mathematical expressions, exact arithmetic and parsing | In development |
| `axiom-symbolic`    | Symbolic manipulation and calculus                     | Planned        |
| `axiom-tensor`      | Multidimensional arrays and numerical operations       | Planned        |
| `axiom-nn`          | Neural network implementation and training             | Planned        |
| `axiom-recognition` | Handwritten mathematical notation recognition          | Planned        |

I intend to keep the tensor and neural network libraries independent of the symbolic mathematics engine so that they can be reused in other projects.

The reasoning behind this structure is recorded in the [Cargo workspace decision](docs/decisions/0001-cargo-workspace.md).

## Roadmap

### Mathematical engine

- [x] Set up the Cargo workspace and development environment.
- [x] Configure automated testing and continuous integration.
- [x] Implement recursive mathematical expressions.
- [x] Implement exact rational arithmetic.
- [ ] Support rational coefficients within expression trees.
- [ ] Parse mathematical expressions from text.
- [ ] Implement algebraic simplification.
- [ ] Implement symbolic differentiation.
- [ ] Solve basic indefinite integrals.
- [ ] Extend the solver to more complex integration techniques.
- [ ] Verify antiderivatives through symbolic differentiation.

### Neural network implementation

- [ ] Implement the tensor library.
- [ ] Implement the forward and backward passes for basic neural network layers.
- [ ] Develop the training and inference routines.
- [ ] Implement convolutional layers and pooling operations.
- [ ] Train a model to recognize individual handwritten mathematical symbols.
- [ ] Evaluate recognition accuracy on unseen handwriting.

### Handwritten integral recognition

- [ ] Identify individual symbols within a handwritten expression.
- [ ] Interpret spatial relationships such as superscripts and fractions.
- [ ] Convert recognized notation into expression trees.
- [ ] Connect the recognition system to the integration engine.
- [ ] Build an interactive application for handwritten input.
- [ ] Evaluate complete solutions against a collection of handwritten integrals.

I'm also interested in investigating whether a trained model can help the symbolic engine select an integration technique when several approaches are available.

## Documentation

I keep a development log to record implementation problems and what I learned while working through them. Architectural decisions are documented separately so that I can revisit the reasoning behind them as the project grows.

- [Architecture decision records](docs/decisions/)
- [Development logs](docs/development-log/)
- [Development workflow and coding conventions](CONTRIBUTING.md)
- [GitHub issues](https://github.com/jordxnsenan/Axiom/issues)