# Parsing mathematical expressions

[Issue #12](https://github.com/jordxnsenan/Axiom/issues/12)

The tokenizer I implemented in [Issue #8](https://github.com/jordxnsenan/Axiom/issues/8) could identify every component of an expression such as

$$
3x^2 + \sin(x) - \frac{2}{9}.
$$

I still needed to determine how those components fit together.

For example, the token sequence begins with `3`, `x`, `^` and `2`. Constructing a multiplication as soon as I encounter `3x` could leave me with the expression $(3x)^2$ if I apply the exponent to the entire product.

The parser needs to finish reading the power before constructing the multiplication.

I implemented a Pratt parser within `axiom-expression`. The grammar and the alternatives I considered are recorded in [ADR-0004](../decisions/0004-expression-parsing.md).

## Reading an expression

The public interface accepts a string and returns an expression tree.

```rust
pub fn parse_expression(input: &str) -> Result<Expression, ParseError>
```

Internally, the parser tokenizes the input and creates a cursor over the resulting sequence.

The cursor keeps track of the previous token and provides access to the next token without consuming it. This became particularly useful when implementing implicit multiplication.

Once the parser has constructed an expression, it checks whether any tokens remain. Without this check, an input such as `2 3` could return a valid expression containing only the first integer.

The resulting tree owns its variable names. The original input and token sequence can both be dropped once parsing finishes.

## Determining where an operand ends

The part of Pratt parsing I found most useful to work through was deciding when a recursive call should return.

Consider the expression

```text
2 + 3 * 4
```

After reading `2`, the parser encounters addition and begins reading its right operand.

Addition has a right binding power of 11. Multiplication has a left binding power of 20, so the recursive call accepts the multiplication and returns the complete expression `3 * 4`.

The original call can then construct the addition.

Subtraction behaves differently when followed by another subtraction.

```text
10 - 3 - 2
```

The first subtraction begins reading its right operand with a minimum binding power of 11. The second subtraction has a left binding power of 10.

At this point, the recursive call returns `3` and leaves the second subtraction for the original call. This produces

$$
(10-3)-2.
$$

Exponentiation uses equal left and right binding powers. Another power is therefore accepted while reading the exponent, which gives `2^3^2` its right-associative grouping.

## Unary negation and negative exponents

I added a `Negate` variant to the expression tree so that unary negation could be represented directly.

```rust
Negate(Box<Expression>)
```

The distinction becomes visible when comparing `-x^2` with `(-x)^2`.

In the first expression, negation applies to the entire power. In the second, the base of the power is already negative.

I assigned unary signs a binding power of 30, between multiplication and exponentiation.

One case I wanted to check carefully was

```text
2^-3^2
```

The first power expects an operand and encounters a minus sign. The minus sign begins reading its own operand, which includes the second power because exponentiation has a higher binding power.

The resulting expression is

$$
2^{-(3^2)}.
$$

I added a regression test that constructs this tree manually and compares it with the parser's result.

## Multiplication without an operator

An explicit multiplication consumes a `*` token before reading its right operand.

With implicit multiplication, the next token already belongs to that operand.

For `3x`, the parser needs to recognize multiplication while leaving the cursor positioned at `x`. Advancing the cursor at this point would discard the variable.

I handled this within `take_infix_operator`. The function checks whether the previous and current tokens form a supported multiplication boundary. When multiplication is inferred, the cursor remains in place.

Both forms of multiplication use the same binding powers.

This also determines how division interacts with an adjacent variable. The expression `2/3x` produces

$$
\left(\frac{2}{3}\right)x.
$$

Including the variable in the denominator requires `2/(3x)`.

## Preserving mathematical operations

The expression library already supports exact rational constants. This raised a question about how the parser should represent an input such as `2/9`.

I decided to preserve the division operation.

```text
Divide
  Constant(2)
  Constant(9)
```

The distinction matters when considering an input such as `1/0`.

The parser can construct a valid division expression even though evaluating it would produce an error. A later stage of the mathematical engine will determine whether the operation is defined and which simplifications are appropriate.

The same reasoning applies to `x - x`. Both occurrences of the variable remain in the tree after parsing.

## Limiting recursion and expression height

Initially, it seemed reasonable to limit the number of recursive parser calls to protect against excessively nested input.

There is another way to construct a deep expression tree.

```text
1 + 1 + 1 + 1 + ...
```

Addition is left-associative. The parser processes consecutive additions in a loop, so the number of active recursive calls remains small even as the resulting tree grows deeper.

A sufficiently long expression could therefore pass the recursion check and cause problems during a later recursive traversal.

I introduced separate limits for parser recursion and expression tree height.

```rust
const MAX_PARSE_DEPTH: usize = 128;
const MAX_TREE_HEIGHT: usize = 256;
```

During construction, each subtree carries its current height.

```rust
struct Subtree {
    expression: Expression,
    height: usize,
}
```

A leaf has height one. A unary operation increases its operand's height by one. A binary operation uses the taller of its two operands.

$$
h = 1 + \max(h_{\text{left}}, h_{\text{right}})
$$

Keeping this information alongside the expression allows each height calculation to take constant time.

Recomputing the height by traversing the existing tree after every addition would make long sequences of additions increasingly expensive. The accumulated work could grow quadratically.

The height information is discarded when parsing finishes.

## Reporting errors

The tokenizer records the original UTF-8 byte range of each token. I reused these ranges when constructing parser errors.

For example, the input

```text
2 + * x
```

produces the following message.

```text
Error: expected an operand at bytes 4..5
```

An unexpected end of input uses an empty range at the end of the original string. This also accounts for trailing whitespace.

During testing, I found that a closing parenthesis at the beginning of an expression produced an `ExpectedOperand` error, while a closing parenthesis after a complete expression produced `UnmatchedClosingParenthesis`.

I adjusted operand parsing to recognize a closing parenthesis at the beginning of the input. Empty function arguments such as `sin()` still produce an `ExpectedOperand` error because the function requires an argument.

## Testing the grammar

I used structural equality to compare parsed expressions with trees constructed through the Rust interface.

This allowed me to check grouping directly. Evaluating both expressions could conceal a difference in structure when two distinct trees happen to produce the same numerical result.

For binary operators, I tested every combination of two operators in an expression of the form

```text
a <operator> b <operator> c
```

The five supported binary operators produce 25 combinations. I defined the expected grouping separately from the binding powers used by the parser.

I also compared implicit multiplication with its explicit equivalent and tested both sides of the recursion and tree height limits.

The parser integration tests can be run independently.

```bash
cargo test --locked -p axiom-expression --test parser
```

## Inspecting a parsed expression

I added an executable example so that I could inspect the structure of an expression without writing a separate Rust program.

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

The example uses a preorder traversal and indents each operand according to its depth.

I can now supply an expression as text and inspect the exact structure that a simplification or differentiation algorithm will receive.