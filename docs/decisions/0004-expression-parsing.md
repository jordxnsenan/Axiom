# ADR-0004: Parsing mathematical expressions

**Status:** Accepted

[Issue #12](https://github.com/jordxnsenan/Axiom/issues/12)

## Context

The tokenizer introduced in [Issue #8](https://github.com/jordxnsenan/Axiom/issues/8) identifies the individual components of a mathematical expression and records their locations in the original input.

The resulting token sequence contains enough information to begin constructing an expression tree. It leaves the relationships between tokens unresolved.

Consider the expression

$$
3x^2 + \sin(x).
$$

The parser needs to recognize that the exponent applies to `x` before the result is multiplied by `3`. It also needs to distinguish the function name `sin` from an ordinary variable.

These decisions determine the structure of the expression passed to the symbolic mathematics engine. An incorrect interpretation at this stage would affect every subsequent calculation involving that expression.

## Decision

Axiom will use a handwritten Pratt parser within the `axiom-expression` library.

The parser will consume the token sequence produced by the existing tokenizer and construct an `Expression` directly. Each operation will use the expression constructors where available.

The parser will borrow the token sequence during construction. Variable names will be copied into the resulting expression tree so that the tree can outlive the original input.

The public interface will accept mathematical input as a string and return either a complete expression tree or a descriptive error.

Parsing will preserve the mathematical operations supplied by the user. Simplification and numerical evaluation will take place separately.

## Mathematical grammar

The initial grammar uses Extended Backus–Naur Form (EBNF).

```ebnf
expression = sum ;

sum = product, { ("+" | "-"), product } ;

product = unary, {
    ("*" | "/"), unary
    | implicit_multiplication, power
} ;

unary = ("+" | "-"), unary
      | power ;

power = primary, [ "^", unary ] ;

primary = integer
        | variable
        | function_call
        | "(", expression, ")" ;

function_call = "sin", "(", expression, ")" ;
```

An integer is a nonnegative integer literal accepted by the tokenizer. A variable is an identifier that is not a reserved function name. An identifier followed by an opening parenthesis is interpreted as a function call.

The `implicit_multiplication` rule represents a permitted boundary between adjacent tokens. The parser checks this condition without consuming an explicit multiplication operator.

A successful parse must consume the entire token sequence.

## Operator precedence

Operators with higher precedence group more tightly than operators with lower precedence.

| Precedence | Operation                                            | Associativity |
| ---------: | :--------------------------------------------------- | :------------ |
|         40 | Exponentiation                                       | Right         |
|         30 | Unary negation and unary plus                        | Right         |
|         20 | Multiplication, implicit multiplication and division | Left          |
|         10 | Addition and subtraction                             | Left          |

Parenthesized expressions are parsed independently of the surrounding operator precedence.

The numerical values assigned to these levels are arbitrary. Their relative order determines how an expression is grouped.

### Associativity

Subtraction is left-associative. The expression

```text
10 - 3 - 2
```

is interpreted as

$$
(10-3)-2.
$$

Exponentiation is right-associative. The expression

```text
2^3^2
```

is interpreted as

$$
2^{(3^2)}.
$$

These interpretations produce different numerical results if the grouping is reversed. Both cases will be covered by structural tests against the expected expression trees.

## Binding powers

Pratt parsing uses binding powers to determine whether an operator belongs to the expression currently being parsed.

Each binary operator has a left and right binding power.

| Operator                | Left binding power | Right binding power |
| :---------------------- | -----------------: | ------------------: |
| `+`                     |                 10 |                  11 |
| `-`                     |                 10 |                  11 |
| `*`                     |                 20 |                  21 |
| `/`                     |                 20 |                  21 |
| Implicit multiplication |                 20 |                  21 |
| `^`                     |                 40 |                  40 |

The parser begins with a minimum binding power of zero. After reading an operand, it examines the next operator.

If the operator's left binding power is below the current minimum, the parser returns the expression it has constructed so far. Otherwise, it accepts the operator and parses its right operand using the operator's right binding power as the new minimum.

For left-associative operators, the right binding power is one greater than the left binding power. This prevents another operator of equal precedence from becoming part of the right operand.

Exponentiation uses equal binding powers. Another exponentiation is therefore allowed within its right operand.

The implementation will use named precedence constants so that these relationships are apparent when reading the parser.

## Unary negation

The existing expression representation supports subtraction between two operands. Unary negation requires a separate decision because it operates on a single expression.

One possible representation of `-x` is multiplication by negative one.

$$
-x=(-1)x
$$

This introduces a multiplication operation that was absent from the original input. It would also cause `-x` and `-1*x` to share the same representation if both were constructed using a negative constant.

Axiom will represent unary negation using a dedicated expression variant.

```rust
Negate(Box<Expression>)
```

This preserves the original operation and allows future mathematical algorithms to handle negation directly.

The distinction is particularly important when parsing powers.

| Input    | Interpretation |
| :------- | :------------- |
| `-x^2`   | `-(x^2)`       |
| `(-x)^2` | `(-x)^2`       |
| `-2^2`   | `-(2^2)`       |
| `2^-3`   | `2^(-3)`       |
| `--x`    | `-(-x)`        |
| `x - -y` | `x - (-y)`     |

A prefix minus sign will parse its operand with a minimum binding power of 30. This allows exponentiation to become part of the operand while leaving multiplication outside it.

A leading positive sign will return its operand unchanged.

## Implicit multiplication

Mathematical expressions frequently omit multiplication symbols.

For example, the tokenizer produces an integer followed by an identifier when given `3x`. The parser will recognize this particular token boundary as multiplication.

The initial implementation will support the following combinations.

| Left token          | Right token         | Example          |
| :------------------ | :------------------ | :--------------- |
| Integer             | Identifier          | `3x`             |
| Integer             | Opening parenthesis | `2(x + 1)`       |
| Closing parenthesis | Opening parenthesis | `(x + 1)(x - 1)` |
| Closing parenthesis | Identifier          | `(x + 1)y`       |

The same rules apply when the identifier begins a supported function call. For example, `3sin(x)` represents the product of `3` and `sin(x)`.

Consecutive letters remain part of the same identifier. The input `xy` therefore represents a variable named `xy`. Multiplication between two named variables can be written explicitly as `x*y`.

Adjacent integer literals will be rejected. The input `2 3` could indicate a missing operator or an accidental space within a number. Inferring multiplication in this case could conceal an input error.

### Interaction with division

The expression `2/3x` has more than one common interpretation.

It could represent

$$
\frac{2}{3}x
$$

or

$$
\frac{2}{3x}.
$$

Axiom will assign implicit multiplication the same precedence and associativity as explicit multiplication.

Under this convention, `2/3x` and `2/3*x` produce the same expression tree. Parentheses are required to include the variable in the denominator.

```text
2/(3x)
```

This convention will be documented alongside the supported mathematical notation.

## Function calls

The initial parser will support sine expressions through the existing `Expression::Sine` variant.

Function calls require parentheses around their argument. Nested expressions are permitted.

```text
sin(x)
sin(2x)
sin(x^2 + 1)
sin(sin(x))
```

The identifier `sin` is reserved for the sine function. Function names are case-sensitive.

An identifier followed by an opening parenthesis will be interpreted as a function call. An unknown function name will produce an error.

One consequence of this rule is that `x(y + 1)` will be rejected when `x` is an ordinary variable. The multiplication must be written explicitly.

```text
x*(y + 1)
```

This avoids silently interpreting a misspelled function such as `sni(x)` as multiplication involving a variable named `sni`.

The rule may need to be reconsidered if Axiom introduces user-defined functions.

## Numerical constants and division

The [numerical constants decision](0003-numerical-constants.md) distinguishes a rational constant from an unevaluated division operation.

The parser will preserve this distinction.

Given the input `2/9`, it will construct a division node containing the integer constants `2` and `9`. A later simplification step can calculate the fraction and replace the division with a single rational constant.

The same rule applies to expressions such as `1/0`.

The expression is syntactically valid. Determining whether it has a defined mathematical value belongs to the evaluation stage.

Preserving the original operations will also allow the solver to explain how an expression changes during simplification.

## Error reporting

The parser will use the byte ranges recorded by the tokenizer when reporting syntax errors.

For example, the input

```text
2 + * x
```

contains a multiplication operator where an operand is required. The error should identify the range `4..5` in the original string.

Errors caused by an unexpected end of input will use an empty range at the end of the original input.

The parser will distinguish between missing operands, unmatched parentheses, unsupported function calls and unexpected trailing tokens.

Tokenization errors will retain their original source information when returned through the public parsing interface.

The initial implementation will report the first error encountered. Recovering from multiple syntax errors in a single expression is outside the scope of this issue.

## Resource limits

The [expression representation decision](0002-expression-representation.md) identified recursive traversal as a potential concern once Axiom began accepting mathematical input.

A deeply nested expression could exhaust the available stack during parsing.

```text
sin(sin(sin(sin(x))))
```

Long sequences of unary operators and right-associative powers can introduce similar problems.

The parser will enforce a maximum recursion depth and return a structured error when the limit is exceeded.

The depth of the resulting expression tree also needs to be considered. A long sequence of additions can produce a deeply nested tree even when the parser processes the additions iteratively.

The implementation will therefore track expression height independently of parser recursion depth. This will allow excessive nesting to be rejected before constructing a tree that could cause problems during traversal or destruction.

The limits will be defined using named constants and tested at their boundaries.

## Alternatives considered

### Precedence-layered recursive descent

A recursive descent parser could implement a separate function for each level of operator precedence.

This approach closely follows the written grammar and would be straightforward to understand. It remains a reasonable alternative for the current set of operators.

I chose Pratt parsing because the precedence and associativity of binary operators can be described in a shared set of rules. Adding a new precedence level would require fewer changes to the surrounding parser structure.

### Precedence climbing

Precedence climbing provides a compact way to parse binary expressions.

It shares much of the underlying approach used by Pratt parsing. Handling prefix operators and future postfix notation would require additional rules around the binary expression parser.

Pratt parsing provides a consistent way to organize these different uses of an operator.

### Shunting-yard algorithm

The shunting-yard algorithm uses explicit stacks to manage operators and operands. It can construct an expression tree iteratively, which would avoid recursive parser calls.

Supporting implicit multiplication and function calls would require additional bookkeeping. The resulting expression tree would still need protection against excessive depth during later operations.

## Computational complexity

For an input containing $n$ bytes, tokenization and parsing are expected to take $O(n)$ time.

The parser will advance through the token sequence without repeatedly scanning previously processed tokens. Constructing the expression tree will move existing subtrees into their parents without cloning them.

The token sequence and resulting expression tree require $O(n)$ space in the worst case. Recursive parser calls require $O(d)$ stack space, where $d$ is the maximum active parsing depth.

These bounds assume that expression height is tracked during construction. Recalculating the height of an entire subtree after each operation could introduce quadratic behaviour for long expressions.

## Consequences

Adding a negation variant requires updating existing operations that examine the expression tree, including variable lookup.

The parser will initially inherit the numerical limits of the tokenizer. In particular, the textual representation of `i64::MIN` cannot currently be tokenized because its positive magnitude exceeds `i64::MAX`.

The initial grammar also retains the tokenizer's restriction to ASCII identifiers.

More advanced notation will require further grammar decisions. Examples include absolute values, factorials and powers applied to function names.

The current decision establishes how Axiom will interpret the mathematical notation supported by its existing expression library.