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

I'm working on the mathematical engine first so that I can develop the integration algorithms independently of the handwriting recognition system.

The `axiom-expression` library can now construct expression trees directly from mathematical input. For example, `3x^2 + sin(x)` produces a tree in which the exponent applies to `x` before the result is multiplied by `3`.

The library supports arithmetic operations, exponentiation, unary negation and sine. Numerical constants are stored as exact rational numbers so that fractional coefficients can be preserved throughout a calculation.

Expressions can also be constructed manually through the Rust interface. Both approaches produce the same `Expression` type, which supports structural equality comparisons and recursive variable lookup.

I'm currently able to inspect how Axiom interprets an expression. Algebraic simplification and symbolic calculus are the next stages of the mathematical engine.

Work on handwriting recognition will begin once the underlying mathematical operations are in place.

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

Variable lookup examines the original expression without simplifying it. Searching for `x` in `x - x` returns `true`, even though the expression simplifies to zero.

### Fractional coefficients

The same constructors can be used to build expressions containing exact fractions.

For example, the term

$$
\frac{2}{9}x^9
$$

can be constructed directly using the `Rational` type.

```rust
use axiom_expression::{Expression, Rational, RationalError};

fn main() -> Result<(), RationalError> {
    let coefficient = Expression::rational(Rational::new(2, 9)?);
    let power = Expression::power(Expression::variable("x"), Expression::integer(9));
    let term = Expression::product(coefficient, power);

    assert!(term.contains_variable("x"));
    assert!(!term.contains_variable("theta"));

    Ok(())
}
```

The coefficient occupies a single leaf in the expression tree. Integers use the same representation with a denominator of one.

The [numerical constants decision](docs/decisions/0003-numerical-constants.md) explains how the library distinguishes a fractional constant from a symbolic division operation.

### Inspecting an expression

The expression library includes an executable example that prints both trees and searches them for variables supplied on the command line.

```bash
cargo run --locked -p axiom-expression --example inspect_expression -- x theta y
```

The search results for the two expressions are shown below.

| Expression         | `x`  | `theta` | `y`   |
| :----------------- | :--- | :------ | :---- |
| `3x² + sin(theta)` | true | true    | false |
| `(2/9)x⁹`          | true | false   | false |

The [expression representation decision](docs/decisions/0002-expression-representation.md) describes how grouping and operand order are preserved within each tree.

## Tokenizing mathematical expressions

The tokenizer accepts a mathematical expression as text and identifies the individual components in the order they appear.

To inspect the tokens produced from the expression used in the earlier example, run the following command from the repository root.

```bash
cargo run --quiet --locked -p axiom-expression --example inspect_tokens -- "3x^2 + sin(theta)"
```

```text
Input: "3x^2 + sin(theta)"

Bytes        Source       Token
0..1         3            Integer(3)
1..2         x            Identifier("x")
2..3         ^            Caret
3..4         2            Integer(2)
5..6         +            Plus
7..10        sin          Identifier("sin")
10..11       (            LeftParenthesis
11..16       theta        Identifier("theta")
16..17       )            RightParenthesis
```

The byte ranges refer to the original UTF-8 input. Each range includes its starting position and excludes its ending position.

The tokenizer can also be used directly through the Rust library.

```rust
use axiom_expression::{TokenKind, TokenizeError, tokenize};

fn main() -> Result<(), TokenizeError> {
    let input = "3x^2";
    let tokens = tokenize(input)?;

    assert_eq!(tokens[0].kind, TokenKind::Integer(3));
    assert_eq!(tokens[1].kind, TokenKind::Identifier("x"));
    assert_eq!(tokens[1].span, 1..2);
    assert_eq!(tokens[2].kind, TokenKind::Caret);
    assert_eq!(tokens[3].kind, TokenKind::Integer(2));

    Ok(())
}
```

### Supported input

| Input                | Examples                |
| :------------------- | :---------------------- |
| Integer literals     | `0`, `42`, `1024`       |
| Identifiers          | `x`, `theta`, `sin`     |
| Arithmetic operators | `+`, `-`, `*`, `/`, `^` |
| Parentheses          | `(`, `)`                |

Identifiers currently consist of consecutive ASCII letters. Whitespace separates tokens and is otherwise ignored.

The tokenizer accepts integer literals from zero to `i64::MAX`. A leading minus sign produces a separate token.

Unsupported characters and integer overflow produce errors containing the affected byte range.

For example, `3x` produces an integer followed by an identifier. When the parser encounters these adjacent tokens, it constructs a multiplication node without requiring an explicit `*`.

The [tokenization development log](docs/development-log/0005-mathematical-tokenization.md) covers identifier borrowing and the handling of source locations.

## Parsing mathematical expressions

The parser constructs an expression tree from mathematical input using the same constructors available through the Rust library.

```rust
use axiom_expression::{ParseError, parse_expression};

fn main() -> Result<(), ParseError> {
    let expression = parse_expression("3x^2 + sin(x) - 2/9")?;

    assert!(expression.contains_variable("x"));

    assert_eq!(parse_expression("2/3x")?, parse_expression("(2/3)*x")?);
    assert_ne!(parse_expression("2/3x")?, parse_expression("2/(3x)")?);

    Ok(())
}
```

To inspect the resulting tree, run the following command from the repository root.

```bash
cargo run --quiet --locked -p axiom-expression --example inspect_parse_tree -- "3x^2 + sin(x) - 2/9"
```

```text
Input: "3x^2 + sin(x) - 2/9"

Subtract
  Add
    Multiply
      Constant(3)
      Power
        Variable(x)
        Constant(2)
    Sine
      Variable(x)
  Divide
    Constant(2)
    Constant(9)
```

Each level of indentation represents another level in the expression tree. The subtraction at the root has two operands. Its left operand contains the sum of the polynomial term and the sine expression. Its right operand contains the division of `2` by `9`.

The parser preserves this division so that a later simplification step can decide whether to replace it with a rational constant.

### Operator precedence

| Operation                   | Notation                          | Associativity |
| :-------------------------- | :-------------------------------- | :------------ |
| Exponentiation              | `^`                               | Right         |
| Unary signs                 | `+`, `-`                          | Right         |
| Multiplication and division | `*`, `/`, implicit multiplication | Left          |
| Addition and subtraction    | `+`, `-`                          | Left          |

Operations are listed from highest to lowest precedence. Parentheses override the default grouping.

| Input        | Interpretation |
| :----------- | :------------- |
| `2 + 3*x`    | `2 + (3*x)`    |
| `10 - 3 - 2` | `(10 - 3) - 2` |
| `2^3^2`      | `2^(3^2)`      |
| `-x^2`       | `-(x^2)`       |
| `(-x)^2`     | `(-x)^2`       |
| `2^-3`       | `2^(-3)`       |
| `2/3x`       | `(2/3)*x`      |

### Implicit multiplication

Axiom accepts several common forms of multiplication without an explicit operator.

| Input            | Equivalent expression |
| :--------------- | :-------------------- |
| `3x`             | `3*x`                 |
| `2(x + 1)`       | `2*(x + 1)`           |
| `(x + 1)y`       | `(x + 1)*y`           |
| `(x + 1)(x - 1)` | `(x + 1)*(x - 1)`     |
| `3sin(x)`        | `3*sin(x)`            |

Consecutive letters form a single identifier. The expression `xy` therefore refers to a variable named `xy`. To multiply two named variables, write `x*y`.

An identifier followed by an opening parenthesis is interpreted as a function call. This means that `x(y + 1)` produces an unknown function error. The corresponding multiplication can be written as `x*(y + 1)`.

Implicit multiplication shares the precedence of explicit multiplication and division. Write `2/(3x)` when the variable belongs in the denominator.

### Functions

The parser currently supports `sin` with a parenthesized argument. Function names are case-sensitive.

```text
sin(x)
sin(2x)
sin(x^2 + 1)
sin(sin(x))
```

### Invalid expressions

Parsing errors retain the byte range of the affected input.

```bash
cargo run --quiet --locked -p axiom-expression --example inspect_parse_tree -- "2 + * x"
```

```text
Input: "2 + * x"
Error: expected an operand at bytes 4..5
```

Here the multiplication operator occupies the position where the parser expected the right operand of addition.

The parser also limits recursion depth and expression tree height. An input that exceeds either limit returns a structured error.

The [expression parsing decision](docs/decisions/0004-expression-parsing.md) contains the complete grammar and the reasoning behind these conventions. I recorded the implementation details in the [parser development log](docs/development-log/0006-expression-parsing.md).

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

The expression library uses the same `Rational` type for all numerical constants. The [development log](docs/development-log/0004-rational-coefficients.md) describes how I incorporated fractional coefficients into the expression tree.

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

GitHub Actions runs the workspace checks on Linux and Windows whenever a commit is pushed. Pull requests targeting `main` also run on macOS, as do pushes to `main` and tagged releases.

The Linux job includes an independent comparison of Axiom's rational arithmetic against Python's `fractions.Fraction`.

## Project structure

Axiom uses a Cargo workspace so that each component can be developed and tested independently.

The expression library provides the mathematical representation shared by the rest of the project. I'm developing the algorithms that manipulate these expressions in `axiom-symbolic`, beginning with algebraic simplification.

| Package             | Purpose                                                                   | Status         |
| :------------------ | :------------------------------------------------------------------------ | :------------- |
| `axiom-cli`         | Command-line interface                                                    | In development |
| `axiom-expression`  | Mathematical expression parsing, tree representation and exact arithmetic | In development |
| `axiom-symbolic`    | Symbolic manipulation and calculus                                        | In development |
| `axiom-tensor`      | Multidimensional arrays and numerical operations                          | Planned        |
| `axiom-nn`          | Neural network implementation and training                                | Planned        |
| `axiom-recognition` | Handwritten mathematical notation recognition                             | Planned        |

I intend to keep the tensor and neural network libraries independent of the symbolic mathematics engine so that they can be reused in other projects.

The reasoning behind this structure is recorded in the [Cargo workspace decision](docs/decisions/0001-cargo-workspace.md).

## Roadmap

### Mathematical engine

- [x] Set up the Cargo workspace and development environment.
- [x] Configure automated testing and continuous integration.
- [x] Implement recursive mathematical expressions.
- [x] Implement exact rational arithmetic.
- [x] Support rational coefficients within expression trees.
- [x] Tokenize mathematical expressions supplied as text.
- [x] Parse token sequences into expression trees.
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