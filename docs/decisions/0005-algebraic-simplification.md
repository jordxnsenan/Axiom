# ADR-0005: Algebraic simplification of mathematical expressions

**Status:** Accepted

[Issue #14](https://github.com/jordxnsenan/Axiom/issues/14)

## Context

The parser introduced in [Issue #12](https://github.com/jordxnsenan/Axiom/issues/12) constructs an expression tree that preserves the mathematical operations supplied by the user.

For example, given the input

```text
(2 + 3) * x + 0
```

the parser constructs an expression containing two additions and a multiplication. The same expression can be written more simply as

$$
5x.
$$

I deliberately kept simplification separate from parsing. Preserving the original expression gives Axiom a record of the operations that appeared in the input, which will eventually allow it to explain how a calculation was performed.

Simplification will also become useful when implementing symbolic calculus.

Consider differentiating

$$
f(x)=3x^2.
$$

Applying the product rule directly gives

$$
f'(x)=0\cdot x^2+3\cdot(2x^1).
$$

Several operations can be simplified immediately. As expressions become more complicated, carrying these unnecessary operations into subsequent calculations increases the size of the expression tree and makes the result harder to interpret.

Axiom needs a way to simplify expressions while preserving their mathematical meaning.

## Decision

Axiom will introduce a separate package named `axiom-symbolic` for algorithms that manipulate mathematical expressions.

The package will depend on `axiom-expression` and use the existing `Expression` and `Rational` types.

The initial simplification algorithm will traverse an expression tree from the leaves towards the root. Each operation will receive simplified operands and apply a set of local mathematical rules.

Numerical calculations will use exact rational arithmetic wherever the result can be represented by the existing numerical type.

The simplifier will make conservative decisions when a transformation depends on information that is unavailable about a variable or expression.

## Package responsibilities

The [Cargo workspace decision](0001-cargo-workspace.md) established that major components of Axiom would be developed as separate packages.

The expression library currently handles mathematical representation and parsing. It provides constructors for building expressions manually and defines how numerical constants are stored.

The symbolic mathematics library will operate on those expressions.

| Package            | Responsibility                                                     |
| :----------------- | :----------------------------------------------------------------- |
| `axiom-expression` | Mathematical representation, parsing and exact rational arithmetic |
| `axiom-symbolic`   | Algebraic simplification and future symbolic calculus algorithms   |

The dependency will run from `axiom-symbolic` to `axiom-expression`.

An application that only needs to parse mathematical input should be able to use the expression library independently of the symbolic mathematics engine.

Both packages will share the same expression representation. Simplifying an expression will therefore require no conversion between intermediate tree formats.

## Mathematical assumptions

Variables will initially represent real numbers.

A variable carries no additional information about the values it can take. In particular, the presence of a variable named `x` gives the simplifier no reason to assume that its value is positive, nonzero or an integer.

Numerical constants will continue to use the exact rational representation described in [ADR-0003](0003-numerical-constants.md).

The initial implementation will have no mechanism for attaching assumptions to variables or retaining mathematical restrictions separately from an expression tree.

These limitations affect which simplification rules can be applied safely.

## Preserving mathematical meaning

Let $E$ represent an expression and $S(E)$ represent the result of simplifying it.

A successful simplification must preserve the value of the original expression for every assignment of its variables where that expression is defined.

$$
S(E)(x)=E(x)
$$

The simplified expression must also preserve the original domain.

$$
\operatorname{Dom}(S(E))=\operatorname{Dom}(E)
$$

The second condition rules out several transformations that would otherwise appear reasonable.

### Division by a symbolic expression

Consider

$$
f(x)=\frac{x}{x}.
$$

For every nonzero value of $x$, the result is one. Replacing the entire expression with a constant would give

$$
g(x)=1.
$$

The domains of these functions differ.

$$
\operatorname{Dom}(f)=\mathbb{R}\setminus\{0\}
$$

$$
\operatorname{Dom}(g)=\mathbb{R}
$$

The original expression is undefined at zero, while the simplified expression has a defined value there.

This distinction matters for symbolic integration. For example, cancelling a common factor in

$$
\frac{x^2-1}{x-1}
$$

produces $x+1$, although the original expression remains undefined at $x=1$.

A future implementation could retain this restriction alongside the simplified expression. Until Axiom has a way to represent such conditions, the simplifier will preserve the original division whenever it cannot establish that cancellation is safe.

### Multiplication by zero

The identity

$$
0\cdot E=0
$$

also requires consideration of the domain of $E$.

For example,

$$
0\cdot(x^2+1)
$$

can safely be replaced with zero for every real value of $x$.

Now consider

$$
0\cdot\frac{1}{x}.
$$

Replacing this expression with zero would remove the restriction at $x=0$.

The same problem arises when subtracting an expression from itself.

$$
\frac{1}{x}-\frac{1}{x}
$$

Although the result is zero wherever the expression is defined, replacing it with a constant would extend its domain.

A simplification rule that discards an operand must account for any domain restrictions that would disappear with it.

## Determining whether an expression is defined everywhere

The simplifier will track whether it can establish that an expression is defined for every real assignment of its variables.

Some expressions can be classified directly. A rational constant is defined everywhere, as is an individual variable under the current mathematical assumptions.

More complicated expressions can inherit this property from their operands.

The initial implementation will use the following rules.

| Expression     | Sufficient condition for being defined everywhere                                   |
| :------------- | :---------------------------------------------------------------------------------- |
| Constant       | Always                                                                              |
| Variable       | Always                                                                              |
| Negation       | The operand is defined everywhere                                                   |
| Sine           | The argument is defined everywhere                                                  |
| Addition       | Both operands are defined everywhere                                                |
| Subtraction    | Both operands are defined everywhere                                                |
| Multiplication | Both operands are defined everywhere                                                |
| Division       | The numerator is defined everywhere and the denominator is a known nonzero constant |
| Power          | The base is defined everywhere and the exponent is a positive integer constant      |

These conditions are intentionally conservative.

For example, the expression

$$
\frac{1}{x^2+1}
$$

is defined for every real value of $x$. Establishing this requires recognizing that $x^2+1$ is strictly positive.

The initial simplifier will have no general mechanism for proving inequalities. It will therefore leave the domain of this expression unclassified.

An unknown result means that the simplifier has insufficient information to establish that a transformation is safe. It makes no claim about whether the expression actually contains a domain restriction.

This approach allows the following distinctions.

| Input             | Result      |
| :---------------- | :---------- |
| `0 * x`           | `0`         |
| `0 * (x + 1)`     | `0`         |
| `0 * sin(x)`      | `0`         |
| `0 * x^2`         | `0`         |
| `0 * (1/x)`       | `0 * (1/x)` |
| `x - x`           | `0`         |
| `sin(x) - sin(x)` | `0`         |
| `1/x - 1/x`       | `1/x - 1/x` |

The information required to make these decisions will be calculated during simplification and discarded when the resulting expression is returned.

## Simplification algorithm

The simplifier will use a postorder traversal of the expression tree.

Each operand will be simplified before the operation containing it is examined.

Consider

$$
(2+3)(x^1+0).
$$

The left operand contains an addition of two numerical constants. Simplifying it produces $5$.

Within the right operand, the exponent of one can be removed before applying the additive identity.

The complete calculation is

$$
\begin{aligned}
(2+3)(x^1+0)
&=5(x^1+0)\\
&=5(x+0)\\
&=5x.
\end{aligned}
$$

By the time the multiplication is examined, its operands have already been reduced to a constant and a variable.

This approach makes it possible to handle nested expressions without repeatedly traversing the entire tree.

### Local simplification

Applying one rule can occasionally introduce another operation that can be simplified immediately.

For example,

$$
(-1)(-x)
$$

can first be rewritten as

$$
-(-x).
$$

Removing the double negation then produces $x$.

When a rule introduces a new operation, the simplifier will apply the relevant local rules to that operation before returning the result.

Previously simplified subtrees should be reused whenever possible.

## Constant folding

Constant folding evaluates supported operations whose operands are known numerical constants.

The existing `Rational` implementation provides checked arithmetic for addition, subtraction, multiplication and division.

For example,

$$
\begin{aligned}
\frac{2}{3}+\frac{1}{6}
&=\frac{4}{6}+\frac{1}{6}\\
&=\frac{5}{6}.
\end{aligned}
$$

The resulting expression will contain a single rational constant.

| Input       | Result |
| :---------- | :----- |
| `2 + 3`     | `5`    |
| `9 - 12`    | `-3`   |
| `4 * 7`     | `28`   |
| `2/4`       | `1/2`  |
| `1/3 + 1/6` | `1/2`  |
| `3/4 * 8/9` | `2/3`  |
| `-(2/3)`    | `-2/3` |
| `2^-3`      | `1/8`  |

Fractional results in this table represent reduced rational constants within the expression tree.

The distinction between a constant and a division operation can be seen by comparing the result of parsing `2/9` with the result of simplifying it.

Parsing constructs a division containing the integer constants `2` and `9`. Simplification can replace that division with a single constant whose numerator is two and whose denominator is nine.

Floating-point approximations will be avoided during symbolic simplification.

An expression such as `sin(1)` will retain its exact symbolic representation.

## Arithmetic identities

The initial implementation will support a small set of arithmetic identities.

In the following tables, $E$ represents an expression whose operands have already been simplified.

### Addition and subtraction

| Input   | Result | Condition                                                   |
| :------ | :----- | :---------------------------------------------------------- |
| `E + 0` | `E`    | Always                                                      |
| `0 + E` | `E`    | Always                                                      |
| `E - 0` | `E`    | Always                                                      |
| `0 - E` | `-E`   | Always                                                      |
| `E - E` | `0`    | Both operands are structurally equal and defined everywhere |

The existing structural equality implementation will be used when comparing operands.

For example, `x + y` and `y + x` are mathematically equivalent, although their expression trees have different operand orders.

Recognizing this equivalence would require additional rules for commutative operations. The initial simplifier will preserve the existing operand order.

### Multiplication and division

| Input    | Result | Condition                       |
| :------- | :----- | :------------------------------ |
| `E * 1`  | `E`    | Always                          |
| `1 * E`  | `E`    | Always                          |
| `E * -1` | `-E`   | Always                          |
| `-1 * E` | `-E`   | Always                          |
| `E * 0`  | `0`    | `E` is defined everywhere       |
| `0 * E`  | `0`    | `E` is defined everywhere       |
| `E / 1`  | `E`    | Always                          |
| `E / -1` | `-E`   | Always                          |
| `0 / E`  | `0`    | `E` is a known nonzero constant |

The simplifier will leave symbolic denominators intact when their values are unknown.

### Unary negation

A dedicated `Negate` variant was introduced in [ADR-0004](0004-expression-parsing.md).

The simplifier can use this representation to recognize double negation directly.

$$
-(-E)=E
$$

Negating a numerical constant will produce another rational constant whenever the result fits within the supported representation.

Negating zero produces zero.

## Exponentiation

Exponentiation requires separate treatment because the validity of several familiar identities depends on the base and exponent.

The identity

$$
E^1=E
$$

preserves the original expression and its domain.

An exponent of zero introduces a different problem.

$$
E^0=1
$$

For this version of Axiom, zero raised to the power of zero will be treated as undefined.

The expression `x^0` must therefore retain its original structure unless the simplifier can establish that the base is nonzero and defined everywhere.

Initially, this rule will apply to known nonzero numerical constants.

### Supported transformations

| Input | Result                | Condition                                                                                  |
| :---- | :-------------------- | :----------------------------------------------------------------------------------------- |
| `E^1` | `E`                   | Always                                                                                     |
| `a^0` | `1`                   | `a` is a known nonzero constant                                                            |
| `0^n` | `0`                   | `n` is a positive integer constant                                                         |
| `a^n` | Exact rational result | `a` is rational and `n` is an integer for which the operation is defined and representable |

The simplifier will preserve unsupported powers after simplifying their operands.

For example, the expression

$$
(x^2)^{1/2}
$$

cannot generally be simplified to $x$ over the real numbers. Its correct simplification is

$$
|x|.
$$

The current expression representation does not support absolute values.

More general rules involving fractional exponents will require further decisions about real-valued domains.

### Integer exponentiation

Checked integer exponentiation will be added to the existing `Rational` type in `axiom-expression`.

The implementation will use exponentiation by squaring.

Consider calculating $2^{13}$. The exponent can be written as

$$
13=8+4+1.
$$

Repeated squaring gives

$$
\begin{aligned}
2^2&=4\\
2^4&=16\\
2^8&=256.
\end{aligned}
$$

The remaining multiplication produces

$$
2^{13}=2^8\cdot2^4\cdot2=8192.
$$

This reduces the number of required multiplications from a quantity proportional to the exponent to one proportional to its logarithm.

Negative integer exponents will be handled using the reciprocal of the base.

$$
\left(\frac{2}{3}\right)^{-2}
=\left(\frac{3}{2}\right)^2
=\frac{9}{4}.
$$

The implementation will need to account for the full range of signed integer exponents. In particular, the magnitude of `i64::MIN` cannot be represented by a positive `i64`.

Each required multiplication will use checked rational arithmetic. The algorithm should avoid unnecessary intermediate calculations that could overflow after the final result has already been obtained.

## Trigonometric expressions

The current expression library supports sine.

The initial simplifier will recognize the exact identity

$$
\sin(0)=0.
$$

Simplifying the argument first allows this rule to handle expressions such as

$$
\sin(2-2)=\sin(0)=0.
$$

Other sine expressions will retain their symbolic form after their arguments have been simplified.

Further trigonometric identities may require decisions about which equivalent representation Axiom should prefer.

For example,

$$
\sin(-x)=-\sin(x)
$$

moves the negation outside the sine operation without reducing the number of nodes in the expression tree.

I have left this transformation outside the initial set of rules.

## Error handling

A mathematical operation can be undefined even when the input is syntactically valid.

The parser accepts `1/0` because it can construct a valid division expression from the supplied tokens. The simplifier has enough information to determine that the denominator is zero.

The public simplification interface will return a structured error when it encounters an undefined operation that it can establish from the available information.

| Input     | Expected behaviour               |
| :-------- | :------------------------------- |
| `1/0`     | Division by zero error           |
| `0/0`     | Division by zero error           |
| `x/0`     | Division by zero error           |
| `1/(2-2)` | Division by zero error           |
| `0^0`     | Undefined power error            |
| `0^-2`    | Undefined power error            |
| `1/x`     | Preserve symbolic division       |
| `x/x`     | Preserve symbolic division       |
| `x^0`     | Preserve symbolic exponentiation |

The simplifier will examine operands before applying any rule that could discard them.

For example,

$$
0\cdot\left(\frac{1}{0}\right)
$$

must produce a division by zero error. Applying the multiplication rule before examining its right operand would conceal the invalid operation.

### Arithmetic overflow

Arithmetic overflow has a different meaning.

The value of $2^{100}$ exists mathematically, although it exceeds the storage capacity of the current rational representation.

Axiom will report arithmetic overflow separately from undefined mathematical operations.

The existing rational arithmetic implementation uses wider intermediate calculations and reduces fractions before checking whether they fit within the supported range. The simplifier will retain this behaviour.

An intermediate expression may still exceed the available storage even when a subsequent operation could have reduced the final result into range.

This is a limitation of evaluating individual operations with fixed-width arithmetic.

## Ownership and the public interface

The simplification function will take ownership of an expression and return the simplified result.

```rust
pub fn simplify(
    expression: Expression,
) -> Result<Expression, SimplificationError>
```

I considered accepting a borrowed expression so that callers could retain the original tree automatically.

The current `Expression` type owns its child expressions through `Box<Expression>`. Constructing a new owned tree from a borrowed input would generally require cloning the portions of the original tree that remain unchanged.

Consider simplifying

$$
E+0.
$$

If the simplifier owns the addition node, it can move the existing left operand directly into the result. The size of that operand has no effect on the cost of transferring ownership.

This becomes useful when a small transformation applies to a large expression.

A caller that needs to retain the original expression can clone it explicitly before simplification. This may be appropriate when recording the intermediate steps of a worked solution.

The public interface will return the existing `Expression` type so that its result can be passed directly to subsequent symbolic algorithms.

## Idempotence

A successful simplification should produce a stable expression.

Applying the simplifier a second time should produce a structurally identical result.

$$
S(S(E))=S(E)
$$

For example, consider the input

```text
((x + 0) * 1) + 0
```

The first call should return `x`. A second call should leave that expression unchanged.

Idempotence does not imply that every mathematically equivalent expression will have the same representation.

For example, `x + y` and `y + x` may both be stable results under the initial rules.

The existing structural equality implementation provides a direct way to test this property.

## Termination

Some algebraic transformations can reverse the effect of others.

For example, expansion can transform

$$
a(b+c)
$$

into

$$
ab+ac.
$$

Factorization can then restore the original expression.

Applying both transformations without a preferred direction could cause a simplification algorithm to continue indefinitely.

Every successful rewrite in the initial implementation will strictly reduce the number of nodes in the expression tree.

Let $N(E)$ denote the number of nodes in an expression. For each applied rewrite from $E$ to $E'$, the following condition must hold.

$$
N(E')<N(E)
$$

Every expression contains a finite number of nodes, and a valid expression contains at least one node. A sequence of successful rewrites must therefore terminate.

Returning an unchanged expression is also a valid outcome.

This restriction will need to be reconsidered when Axiom introduces transformations that rearrange an expression or temporarily increase its size.

## Resource limits

The parser already limits recursion depth and expression tree height.

Expressions can also be constructed manually through the Rust interface. These expressions may exceed the limits enforced during parsing.

The symbolic mathematics library will therefore need to account for traversal depth independently of the parser.

Excessively deep input should produce a structured error before recursive simplification exhausts the available stack.

The implementation will also need to consider how deeply nested owned expressions are released when simplification fails. Returning an error does not automatically prevent recursive destruction of the remaining tree.

Traversal limits and their boundary conditions will be covered by tests.

## Alternatives considered

### Repeated simplification until a fixed point

One approach would be to traverse the entire expression tree repeatedly until a traversal produces no further changes.

This would allow a rule applied during one pass to expose a new simplification opportunity during the next.

The approach is straightforward to describe, although it may require examining large portions of an expression that have already reached a stable form.

Repeated traversal also requires careful control over transformations that can reverse one another.

The initial set of rules can be handled during a bottom-up traversal with additional local simplification where necessary.

### Simplification during expression construction

Another possibility would be to apply mathematical identities within the existing expression constructors.

For example, `Expression::sum` could immediately return its left operand when supplied with zero as its right operand.

This would make it difficult to preserve the original expression supplied by the user. It would also change the behaviour of constructors that currently represent mathematical operations without evaluating them.

Keeping simplification separate allows the parser to preserve the input and gives callers control over when mathematical transformations occur.

### Equality saturation

Equality saturation maintains multiple equivalent representations of an expression within a structure commonly referred to as an e-graph.

For example, the expressions

$$
x+x,\qquad 2x,\qquad x\cdot2
$$

could belong to the same equivalence class.

A cost function could then select a preferred representation from the available alternatives.

This may become useful when Axiom needs to explore different forms of an expression before selecting an integration technique.

Implementing equality saturation would require additional decisions about expression equivalence, search limits and the cost of different representations. Conditional mathematical identities would also require a way to track their assumptions.

The current simplification rules do not justify that additional complexity.

## Computational complexity

Let $n$ represent the number of nodes in an expression tree and $h$ its height.

A postorder traversal visits each original node once. The basic traversal therefore requires $O(n)$ time and $O(h)$ recursive stack space.

Most local identity checks require constant time.

Information about whether an expression is defined everywhere will be calculated alongside its simplified representation. This avoids repeatedly traversing an existing subtree whenever an operation needs to examine its domain.

The parser uses a similar approach when tracking expression tree height during construction.

Integer exponentiation requires $O(\log |k|)$ arithmetic operations for a nonzero integer exponent $k$.

Structural equality comparisons introduce additional work. Comparing two expressions may require visiting every node in the smaller tree. Repeated comparisons across different levels of a sufficiently nested expression could increase the overall cost beyond linear time.

The initial implementation will avoid claiming a linear bound for the complete simplification algorithm until the cost of these comparisons and local rewrites has been accounted for.

The resulting expression requires at most $O(n)$ storage under the initial rewrite rules.

## Verification

The simplifier will be tested using both parsed expressions and expressions constructed manually through the Rust interface.

Individual transformation tests will compare the resulting tree with an independently constructed expected expression.

Additional tests will check properties that apply across multiple simplification rules.

### Mathematical value

For expressions that can be evaluated exactly, the original and simplified expressions should produce equal rational values wherever both are defined.

### Domain preservation

Tests will include variable assignments at which the original expression is undefined.

For example, testing `0 * (1/x)` exclusively with nonzero values of `x` would fail to detect an incorrect simplification to zero.

The behaviour at `x = 0` is the important part of this case.

### Idempotence

Each supported category of expression will include tests that simplify an expression twice and compare the two results using structural equality.

### Numerical boundaries

Arithmetic tests will cover the limits of the rational representation, including negative exponents and calculations whose intermediate values exceed the range of a signed 64-bit integer.

Independent numerical comparisons may also be used to identify mistakes in the implementation. Agreement over a finite collection of inputs cannot establish that an algebraic transformation is valid for every possible assignment.

The mathematical justification for each rule remains part of its specification.

## Consequences

The initial simplifier will be able to remove unnecessary arithmetic operations and evaluate supported numerical expressions while preserving exact rational coefficients.

Some expressions that could be simplified through additional mathematical reasoning will remain unchanged.

For example, Axiom will initially preserve

$$
\frac{x^2+1}{x^2+1}
$$

even though its denominator is strictly positive over the real numbers.

Supporting this transformation would require a way to establish that the denominator cannot be zero.

Combining like terms and collecting symbolic factors will also require decisions about how equivalent expressions should be represented. Polynomial expansion and factorization may be useful for different integration techniques, even when one representation contains more nodes than another.

These operations will be developed separately as the symbolic mathematics engine grows.

The initial implementation establishes a set of transformations that subsequent differentiation and integration algorithms can call without making assumptions about the values of the variables involved.