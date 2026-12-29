# Exact rational arithmetic

[Issue #4](https://github.com/jordxnsenan/Axiom/issues/4)

Integrating a polynomial can introduce fractional coefficients even when every coefficient in the original expression is an integer.

For example,

$$
\int 2x^8 \, dx = \frac{2}{9}x^9 + C
$$

The coefficient $2/9$ has no exact representation in binary floating-point arithmetic. If Axiom differentiates the result to verify its answer, it should be able to recover the original coefficient exactly.

I implemented a standalone `Rational` type in `axiom-expression` so that I could develop and test the arithmetic independently of the expression tree.

## Representing fractions

Each rational number stores its numerator and denominator as signed 64-bit integers.

I wanted equivalent fractions to have identical stored values. For example, constructing `2/4` or `-3/-6` should produce the same result as constructing `1/2`.

The constructor uses the Euclidean algorithm to calculate the greatest common divisor of the two components. Dividing both components by this value reduces the fraction to its lowest terms.

I also kept the denominator positive so that any negative sign appears in the numerator.

| Input   | Stored fraction |
| ------- | --------------- |
| `6/8`   | `3/4`           |
| `4/-6`  | `-2/3`          |
| `-3/-6` | `1/2`           |
| `0/15`  | `0/1`           |

Zero required no special case in the reduction algorithm. For any positive denominator $d$, the greatest common divisor of $0$ and $d$ is $d$.

Since every valid fraction has a unique representation, Rust's derived equality implementation can compare the stored fields directly.

## When to check for overflow

The most interesting implementation problem was deciding when an arithmetic operation should report an overflow.

Consider the following addition, where $M$ is the largest value an `i64` can store.

$$
\frac{M}{2} + \frac{M}{2}
= \frac{2M}{2}
= M
$$

The intermediate numerator exceeds the range of an `i64`, even though the final answer fits.

Checking for overflow immediately after adding the numerators would incorrectly reject this calculation.

I used `i128` for intermediate arithmetic and delayed the conversion back to `i64` until after reducing the result.

### Why `i128` is sufficient

Multiplying two signed 64-bit integers produces a result with a magnitude of at most $2^{126}$, which fits within an `i128`.

Addition and subtraction require a slightly different argument because both numerators may need to be scaled before they are combined.

Every stored denominator is positive and at most $2^{63} - 1$. The factor used to scale either numerator cannot exceed this value.

The magnitude of each scaled numerator is therefore bounded by

$$
2^{63}(2^{63} - 1) < 2^{126}.
$$

Adding or subtracting two values with magnitudes strictly below $2^{126}$ produces a result with magnitude strictly below $2^{127}$.

This leaves enough room to complete the calculation before reducing the fraction.

If either reduced component falls outside the range of an `i64`, the operation returns `RationalError::Overflow`.

## Arithmetic operations

Addition and subtraction use a shared helper called `with_common_denominator`.

For two positive denominators $b$ and $d$, the least common denominator is

$$
\frac{bd}{\gcd(b,d)}.
$$

The helper calculates the scaling factors using the greatest common divisor before multiplying the numerators. This avoids unnecessarily large intermediate values when the denominators share a common factor.

Multiplication uses the product of the numerators and the product of the denominators. Division multiplies by the reciprocal of the second fraction after checking whether its numerator is zero.

I exposed these operations through checked methods so that callers can decide how to handle an unsuccessful calculation.

```rust
let left = Rational::new(1, 3).unwrap();
let right = Rational::new(1, 6).unwrap();

let result = left.checked_add(right);

assert_eq!(result, Rational::new(1, 2));
```

The library distinguishes between an attempt to construct a fraction with a zero denominator and an attempt to divide by a rational number whose value is zero.

## Checking the implementation against Python

The Rust tests covered specific calculations and mathematical identities. I also wanted an independent way to check the results, particularly near the limits of signed 64-bit integers.

I used Python's `fractions.Fraction` as a reference because it performs exact arithmetic using arbitrary-precision integers.

The comparison can be reproduced from the repository root.

```bash
python3 scripts/verify_rationals.py
```

The script generates the inputs and sends them to a single Rust process. Python calculates the expected answer for each operation and checks whether the reduced result fits within Axiom's storage limits.

I compared the stored numerator and denominator directly. Comparing only the numerical value would allow an incorrectly reduced result such as `2/4` to pass when the expected representation was `1/2`.

### Input selection

For fraction construction, I used every integer from -100 to 100 inclusive, along with four values near the limits of an `i64`.

```text
i64::MIN
i64::MIN + 1
i64::MAX - 1
i64::MAX
```

Using all 205 values as both numerators and denominators produced 42,025 construction cases.

For arithmetic, I selected 14 numerators and 11 positive denominators. This produced 154 input fractions, some of which represented the same numerical value.

I tested all four arithmetic operations on every ordered pair of inputs.

$$
154^2 \times 4 = 94{,}864
$$

### Results

The verification run used Rust 1.100.1 and Python 3.12.16 on Linux.

| Outcome                  | Construction | Arithmetic |
| :----------------------- | -----------: | ---------: |
| Exact result             |       41,667 |     53,534 |
| Overflow after reduction |          153 |     39,636 |
| Zero denominator         |          205 |          0 |
| Division by zero         |            0 |      1,694 |
| Mismatches               |            0 |          0 |

All 136,889 comparisons agreed with the reference implementation.

The large number of overflow cases comes from deliberately including values near the integer boundaries. It does not indicate how frequently overflow will occur when solving integrals.

I added the comparison script to the Linux job in GitHub Actions so that future changes to the arithmetic implementation are checked against the same inputs.

## Limitations

The current implementation can only store fractions whose reduced components fit within signed 64-bit integers.

Repeated symbolic transformations could eventually produce coefficients outside that range. The checked methods allow the solver to report these cases explicitly.

Once the integration engine is working, I plan to measure how often this limitation occurs on actual mathematical expressions before deciding whether to implement arbitrary-precision arithmetic.