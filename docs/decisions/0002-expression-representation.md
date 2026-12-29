# ADR-0002: Representing mathematical expressions as trees

**Status:** Accepted

## Context

Consider the expressions `(x + 1)²` and `x² + 1`. Both contain the same variable and integer constants, but the placement of the exponent changes the meaning of the expression.

Axiom needs to preserve this grouping when it reads an expression. The symbolic integration engine will also need access to individual parts of the expression so that it can apply mathematical rules to them.

## Decision

The `axiom-expression` library represents mathematical expressions using a recursive Rust enum called `Expression`.

Integer constants and named variables form the leaves of the tree. Each operation owns its operands through `Box<Expression>`.

For example, the root of `3x² + sin(x)` is an addition. Its left child represents the product of `3` and `x²`, while its right child represents `sin(x)`.

Binary operations preserve the order in which their operands are supplied. Functions such as sine store a single argument.

The library provides constructors that handle the allocation of child expressions.

## Why a recursive enum?

Rust needs to know the size of `Expression` at compile time. Storing another `Expression` directly inside an enum variant would make that impossible.

A `Box<Expression>` has a known size regardless of how many operations appear beneath it. This allows expressions of different depths to share the same underlying type.

Pattern matching also makes it easier to identify which algorithms need updating when a new operation is introduced. A match that explicitly handles every existing variant will fail to compile if a new variant is added without a corresponding match arm.

## Expression equality

Equality compares the contents and structure of two expression trees.

For example, `x + 2` and `2 + x` compare as unequal because their operands appear in different positions. Both expressions have the same mathematical value under ordinary arithmetic.

Keeping the original operand order makes it possible to show how an expression changes during a simplification step. Determining whether two different trees are mathematically equivalent is a separate problem.

## Constructing an expression

Constructors preserve the operations supplied by the caller.

```rust
let quotient = Expression::quotient(
    Expression::integer(1),
    Expression::integer(0),
);
```

This creates a tree representing `1/0`. No division takes place during construction.

An evaluator would need to report that the denominator is zero. A symbolic expression such as `1/(x - 1)` would require further analysis because the denominator depends on the value of `x`.

## Alternatives considered

Storing the original expression as a string would make it easy to reproduce the user's input. Applying a mathematical rule would still require identifying the operands and their relationships, which would involve parsing the string.

Another option was to use reference-counted nodes so that identical subexpressions could share memory. This could be useful when symbolic transformations produce large expressions with repeated terms. There is currently no benchmark data to justify the additional ownership complexity.

## Limitations

Each boxed child requires a heap allocation. Cloning an expression also copies the entire tree, which could become expensive during repeated symbolic transformations.

Recursive algorithms use stack space proportional to the height of the tree. Once Axiom accepts user input, deeply nested expressions will need to be considered when implementing the parser and traversal algorithms.

At the time of this decision, the only numerical constants supported by `Expression` were signed 64-bit integers.