# Representing mathematical expressions

[Issue #2](https://github.com/jordxnsenan/Axiom/issues/2)

Before working on integration, I needed a way to represent the expressions that the solver would receive.

I used `3x² + sin(theta)` as an example throughout development. It contains a nested power and a function with a different variable, which made it useful for testing how the library handles multiple levels of an expression.

I added `axiom-expression` as the first library package in the workspace.

## Building the expression tree

The `Expression` enum supports integer constants, named variables, the four basic arithmetic operations, exponentiation and sine.

The first problem I encountered was how to define an expression that contained other expressions. A direct recursive definition would require Rust to determine the size of a type that contains additional instances of itself.

I used `Box<Expression>` to store each child on the heap. The size of the pointer is known at compile time, even when the expression it points to contains several more operations.

Each node owns its children. One consequence of this is that using the same expression in two different parts of a tree currently requires cloning it.

The [expression representation decision](../decisions/0002-expression-representation.md) covers the alternatives I considered.

## Simplifying expression construction

Initially, constructing a squared variable required writing the allocation explicitly.

```rust
let square = Expression::Power(
    Box::new(Expression::Variable("x".into())),
    Box::new(Expression::Integer(2)),
);
```

This became repetitive when writing tests for larger expressions. I added constructor functions to move the allocation details into the library.

The same expression can now be written as:

```rust
let square = Expression::power(
    Expression::variable("x"),
    Expression::integer(2),
);
```

Building the original example then takes a few statements.

```rust
let term = Expression::product(Expression::integer(3), square);
let sine = Expression::sine(Expression::variable("theta"));
let expression = Expression::sum(term, sine);
```

Both approaches produce the same tree.

## Searching for variables

I implemented `contains_variable` to determine whether a particular variable appears anywhere in an expression.

The method performs a depth-first search. When it reaches a variable, it compares the stored name with the requested name. Integer constants always return `false`.

For binary operations, the search begins with the left operand. Rust's short-circuit evaluation allows the method to return immediately if it finds a match there.

```rust
left.contains_variable(name) || right.contains_variable(name)
```

The search borrows the expression and requires no additional heap allocations.

For a tree containing $n$ nodes, the worst-case running time is $O(n)$, assuming variable names have bounded length. The recursive calls require $O(h)$ stack space, where $h$ is the height of the tree.

## Variable occurrence and mathematical dependence

An interesting case came up while testing variable lookup.

```rust
let expression = Expression::difference(
    Expression::variable("x"),
    Expression::variable("x"),
);

assert!(expression.contains_variable("x"));
```

The expression `x - x` simplifies to zero, so its value is independent of `x`. The original expression still contains two occurrences of the variable.

I kept the lookup method limited to inspecting the tree. Establishing whether an expression actually depends on a variable will require mathematical reasoning beyond a tree traversal.

This distinction will matter when the integration engine needs to determine which parts of an expression can be treated as constants.

## Testing

I tested expression grouping by constructing `(x + 1)²` and `x² + 1` separately and checking that their trees were unequal.

For the constructor tests, I built the expected trees directly using the enum variants. Using the constructors to build both sides of an assertion could allow the same implementation mistake to appear in the expected result.

Other tests check case-sensitive variable lookup and whether subtraction preserves operand order. I also included a test that constructs a quotient with a zero denominator to confirm that construction does not evaluate the expression.

The documentation for `contains_variable` includes an example that Cargo executes as part of the test suite.

## Inspecting an expression

I added an executable example so that I could inspect a tree without writing a separate test for each variable.

```bash
cargo run --locked -p axiom-expression --example inspect_expression -- x theta y
```

The example prints the tree for `3x² + sin(theta)` followed by the search results.

```text
Contains x? true
Contains theta? true
Contains y? false
```

At this point, expressions had to be constructed through the Rust interface. The numerical constants were also limited to integers, which led to the next problem of representing fractional coefficients exactly.