# ADR-0003: Representing numerical constants as rational numbers

**Status:** Accepted

## Context

The original expression tree stored numerical constants as signed 64-bit integers. This worked for expressions such as `3x² + 1`, although representing a fractional coefficient required constructing a division operation.

This becomes inconvenient when applying integration rules.

For example,

$$
\int 2x^8 \, dx = \frac{2}{9}x^9 + C
$$

The coefficient $2/9$ is a known numerical value. Storing it as a division operation would require subsequent algorithms to evaluate that part of the tree before using the coefficient in another calculation.

The introduction of the `Rational` type made it possible to store these values directly.

## Decision

All numerical constants in the expression tree use the `Constant(Rational)` variant.

Integers are represented as rational numbers with a denominator of one. The existing `Expression::integer` constructor remains available so that callers can construct ordinary integer expressions without explicitly creating a fraction.

The library also provides an `Expression::rational` constructor that accepts an existing `Rational` value.

| Numerical value | Stored representation |
| :-------------- | :-------------------- |
| `5`             | `5/1`                 |
| `-3`            | `-3/1`                |
| `2/9`           | `2/9`                 |
| `6/3`           | `2/1`                 |
| `0`             | `0/1`                 |

The `Rational` implementation remains responsible for reducing fractions and validating their components.

## Alternatives considered

### Separate integer and fraction variants

Keeping the existing `Integer` variant and introducing a separate variant for fractions would have required fewer changes to the original implementation.

The difficulty with this approach is that an integer could have two different representations within the same tree. For example, `Integer(2)` and a rational constant containing `2/1` would represent the same value.

Algorithms that operate on numerical constants would need to account for both cases. Equality comparisons would also require additional logic or a rule for converting between the two representations.

Every supported integer can already be represented exactly by the `Rational` type.

### Representing fractions through division

The existing `Divide` variant can represent a fraction by storing its numerator and denominator as separate expressions.

This requires three expression nodes to represent a value that can otherwise be stored in a single leaf. It also makes identifying numerical coefficients more complicated because the operands of a division operation can themselves contain variables.

## Numerical constants and symbolic division

The `Divide` variant remains part of the expression tree.

A rational constant stores a numerical value. A division node records an operation that has yet to be evaluated.

For example, the following expressions represent the same mathematical value once the division is evaluated.

```rust
use axiom_expression::{Expression, Rational, RationalError};

fn main() -> Result<(), RationalError> {
    let half = Expression::rational(Rational::new(1, 2)?);
    let reduced = Expression::rational(Rational::new(2, 4)?);
    let quotient = Expression::quotient(Expression::integer(1), Expression::integer(2));

    assert_eq!(half, reduced);
    assert_ne!(half, quotient);

    Ok(())
}
```

This follows the structural equality rules established in [ADR-0002](0002-expression-representation.md).

A future simplification algorithm can replace a division node with a rational constant when both operands are known and the operation is valid. Preserving the original operation also makes it possible to include that calculation in a worked solution.

## Consequences

Symbolic algorithms can handle numerical coefficients through a single expression variant. An operation that produces a fractional result can pass that value directly to the next calculation.

The change also applies to numerical exponents. Expressions such as $x^{1/2}$ can now be represented with a rational constant as the exponent.

Code that previously constructed or matched the `Integer` variant directly needs updating. Code using `Expression::integer` continues to work without modification.

The numerical limits of the `Rational` implementation still apply. Both components of a reduced fraction must fit within signed 64-bit integers.