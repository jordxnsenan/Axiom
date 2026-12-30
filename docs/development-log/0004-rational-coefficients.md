# Rational coefficients in expression trees

[Issue #6](https://github.com/jordxnsenan/Axiom/issues/6)

After implementing exact rational arithmetic, I could perform calculations involving fractions independently of the expression library. I still needed a way to store those results inside an expression.

I used the term

$$
\frac{2}{9}x^9
$$

as a starting point. This is the result of applying the power rule to $2x^8$, excluding the constant of integration.

Previously, representing the coefficient required constructing a division node with `2` and `9` as its children. I wanted the integration engine to be able to calculate a coefficient once and store the result directly in the tree.

## Changing the numerical representation

I replaced the `Integer(i64)` variant with `Constant(Rational)`.

I considered keeping both representations, although this would have introduced an additional question whenever an arithmetic operation produced a whole number. Should the result remain a fraction with a denominator of one, or should it become an integer expression?

Using the same representation for both values removed the need to make that decision.

I recorded the alternatives in the [numerical constants decision](../decisions/0003-numerical-constants.md).

## Converting integers into rational numbers

The existing expression constructors made frequent use of `Expression::integer`. I wanted to preserve that interface because constructing an integer should remain straightforward.

My first consideration was how to handle the conversion internally. The existing `Rational::new` constructor returns a `Result` because an arbitrary numerator and denominator may form an invalid or unrepresentable fraction.

Converting an integer has no such failure case. Every `i64` can be stored as a numerator with a denominator of one, including `i64::MIN`.

I implemented Rust's `From` trait for this conversion.

```rust
impl From<i64> for Rational {
    fn from(value: i64) -> Self {
        Self {
            numerator: value,
            denominator: 1,
        }
    }
}
```

There is no need to calculate a greatest common divisor here because the greatest common divisor of any integer and one is always one.

Implementing `From` also provides the corresponding `Into` conversion through Rust's standard library. This was useful when constructing expected expression trees in the tests.

## Building a fractional term

The new constructor accepts an existing rational number. Any errors associated with constructing the fraction are handled before it becomes part of the expression.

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

The resulting tree contains five expression nodes. The previous representation required seven because the coefficient occupied a division node and two integer leaves.

The exponent is also stored as a rational number. Inspecting the tree shows a coefficient of `2/9` and an exponent of `9/1`.

## Preserving the original expression

One of the tests I found particularly useful involved a coefficient of zero.

$$
\frac{0}{7}x
$$

The rational constructor reduces $0/7$ to $0/1$ immediately. The expression constructor then builds a multiplication node containing zero and the variable `x`.

The mathematical value of the expression is zero, but searching the tree for `x` still returns `true`.

This is consistent with the behaviour I documented when implementing variable lookup in [Issue #2](0002-mathematical-expressions.md). Simplifying the multiplication would remove information about the original expression before the solver had an opportunity to explain that step.

I also tested the distinction between a rational constant and an unevaluated quotient. A constant containing `2/9` compares as unequal to a division node containing `2` and `9`. Their internal structures differ even though evaluating the division would produce the same value.

## Testing

I extended the existing tests to cover integer conversion at both ends of the signed 64-bit range.

I also constructed expressions with fractional coefficients at different depths in the tree. One example was

$$
\sin\left(\frac{4}{-6}x\right).
$$

The expected tree contains a coefficient of $-2/3$ inside the sine argument. This checks that the normalized value is preserved when it becomes part of a larger expression.

Another test involved the quotient

$$
\frac{\frac{1}{2}x}{y-\frac{1}{3}}.
$$

Searching for `x` and `y` confirmed that variable lookup still examined both operands of the division. Searching for `z` returned `false`.

The workspace contained 37 passing tests after these changes.

I also reran the independent arithmetic comparison from [Issue #4](0003-rational-arithmetic.md). All 136,889 comparisons continued to agree with Python's `fractions.Fraction` implementation.

## Inspecting the updated trees

I extended the executable example to display both the original expression and the new fractional term.

```bash
cargo run --locked -p axiom-expression --example inspect_expression -- x theta y
```

The example searches each tree for the variable names supplied on the command line.

| Expression         | `x`  | `theta` | `y`   |
| :----------------- | :--- | :------ | :---- |
| `3x² + sin(theta)` | true | true    | false |
| `(2/9)x⁹`          | true | false   | false |

I moved the printing and variable lookup code into a shared `inspect_expression` function. It borrows the expression and accepts the variable names as a slice, allowing the same input to be reused across both searches.

## Implications for symbolic integration

When implementing the power rule, the integration engine will need to calculate a new coefficient and exponent.

For a term of the form $ax^n$, where $n \neq -1$, the rule is

$$
\int ax^n \, dx = \frac{a}{n+1}x^{n+1}+C.
$$

Both numerical calculations can now use the checked arithmetic methods provided by `Rational`. Their results can be stored directly in the expression tree.

The integration algorithm itself still needs to be implemented. The current library provides the representation and arithmetic that it will use.