# Tokenizing mathematical expressions

[Issue #8](https://github.com/jordxnsenan/Axiom/issues/8)

Up to this point, every expression in Axiom had to be constructed through the Rust interface. Even a relatively short expression such as

$$
3x^2 + \sin(x) - \frac{2}{9}
$$

required several calls to expression constructors.

I wanted to be able to supply the same expression as text.

```text
3x^2 + sin(x) - 2/9
```

Before constructing an expression tree from this input, I needed a way to identify the individual components and keep track of where they appeared in the original string.

I implemented the tokenizer within `axiom-expression`.

## Representing tokens

I separated the contents of a token from its location in the input.

```rust
pub struct Token<'a> {
    pub kind: TokenKind<'a>,
    pub span: Range<usize>,
}
```

The `TokenKind` enum describes what the tokenizer recognized. Integer and identifier tokens carry their associated values, while operators and parentheses can be represented by their enum variants alone.

Consider the expression `x + x`. Both occurrences of `x` produce an `Identifier("x")` token, although the first occupies the range `0..1` and the second occupies `4..5`.

Keeping this information allows the parser to distinguish between different occurrences of the same variable when reporting an error.

The end of each range is exclusive, following Rust's convention for slicing strings.

## Borrowing identifiers

The expression tree owns its variable names as `String` values. I used borrowed string slices for identifiers in the tokenizer.

```rust
Identifier(&'a str)
```

When the tokenizer encounters `theta`, the original input already contains the complete identifier. Allocating another string would involve copying text that is available for the duration of tokenization.

The lifetime parameter ties the borrowed identifier to the original input. Rust therefore requires the input to remain valid for as long as the returned tokens borrow from it.

This will affect how I implement the parser. An expression tree that needs to outlive the input will have to take ownership of the variable names it stores.

## Reading the input

I used `char_indices()` to iterate through the input. Each iteration provides the next character and its starting byte offset.

Operators and parentheses occupy a single character. Reading an integer requires consuming consecutive digits until another character is encountered. Identifiers follow a similar process using ASCII letters.

Both operations use the same helper function.

```rust
fn consume_while(characters: &mut CharIndices<'_>, matches: impl Fn(char) -> bool) {
    while characters.as_str().starts_with(&matches) {
        characters.next();
    }
}
```

The caller supplies the condition that determines whether the next character belongs to the current token.

For example, when reading `123x`, the main loop encounters `1` and the helper consumes the remaining digits. The iterator is then positioned at `x`, allowing the next iteration to process it as an identifier.

I kept the initial identifier rules fairly simple. Consecutive ASCII letters form a single name and capitalization is preserved.

## Whitespace and source locations

Removing whitespace before tokenization would introduce a problem with inputs such as `1 2`. Removing the space would turn two separate integer literals into `12`.

Instead, the tokenizer skips whitespace as it encounters it. This also preserves the original byte offsets.

One detail that became important during testing was the difference between a character position and a byte offset. Rust strings use UTF-8, so a character can occupy several bytes.

I used an em space in one of the integration tests.

```rust
let input = "12\u{2003}* theta";
```

The em space occupies three bytes. The multiplication operator therefore begins at byte offset five, even though it is the fourth character in the string.

| Source  | Byte range |
| :------ | :--------- |
| `12`    | `0..2`     |
| `*`     | `5..6`     |
| `theta` | `7..12`    |

Using byte offsets also makes it possible to retrieve the original text associated with a token directly.

```rust
let source = &input[token.span];
```

This was particularly useful when implementing the token inspection example.

## Integer literals and overflow

The tokenizer converts integer literals into `i64` values to remain consistent with the numerical representation used elsewhere in the expression library.

I read the complete sequence of digits before attempting the conversion.

An advantage of this approach is that an overflow error can identify the entire literal that caused the problem. A future interface could use this information to highlight the relevant part of the input.

I tested this using a string containing 50,000 consecutive digits.

```rust
let digits = "9".repeat(50_000);
let input = format!("x+{digits}*2");
```

The tokenizer returned an overflow error covering the range `2..50002`. The multiplication operator immediately following the integer was excluded from the reported range.

I also tested the largest representable positive integer and a literal exceeding that value by one.

There is a limitation involving the smallest signed 64-bit integer that I will need to revisit when implementing unary negation.

The value `-9223372036854775808` can be represented by an `i64`. Since the tokenizer treats the minus sign as a separate token, it attempts to convert `9223372036854775808` into a positive integer. That magnitude exceeds `i64::MAX`, causing the conversion to fail.

## Separating tokenization from parsing

The tokenizer accepts the input `(x+` even though it is an incomplete mathematical expression.

Each character belongs to a supported token. Determining that an operand and a closing parenthesis are missing requires examining how those tokens relate to one another.

I added a test for this behaviour so that future changes to the tokenizer preserve that distinction.

There are several other decisions that I have left to the parser. For example, `3x` produces an integer followed by an identifier. The tokenizer does not insert a multiplication operator between them.

Similarly, `sin` is treated as an identifier. Recognizing a function call will require examining the tokens that follow it.

The distinction between a fractional constant and a division operation from [Issue #6](0004-rational-coefficients.md) also applies here. The input `2/9` produces two integer tokens separated by a slash. Its eventual representation in the expression tree will depend on how the expression is processed.

## Inspecting tokens

I added an executable example so that I could inspect the results of tokenization without writing a new test for each expression.

```bash
cargo run --quiet --locked -p axiom-expression --example inspect_tokens -- "-0042theta"
```

```text
Input: "-0042theta"

Bytes        Source       Token
0..1         -            Minus
1..5         0042         Integer(42)
5..10        theta        Identifier("theta")
```

The integer in this example occupies four bytes in the input. Converting it to its numerical value removes the leading zeroes, although the original representation remains available through the stored byte range.

The example accepts the expression as a single command-line argument so that whitespace is preserved. Invalid input produces an error message through standard error and an unsuccessful exit code.

## Testing

I wrote twelve integration tests for the tokenizer. The original expression from the issue produces thirteen tokens, and the test checks the type and byte range of every token in the sequence.

Other tests cover empty input, adjacent identifiers and integers, and the handling of unsupported characters. I also checked that the tokenizer reports the first error when an input contains more than one invalid character.

The tokenizer tests can be run independently.

```bash
cargo test --locked -p axiom-expression --test tokenizer
```

I included an executable example in the documentation for `tokenize` that demonstrates how to recover an identifier from the original input using its byte range.

The workspace contained 50 passing tests after these changes.

## Next steps

The next stage is to construct an expression tree from the resulting token sequence.

For example, `2 + 3 * x` should produce an addition node whose right operand is a multiplication. Adding parentheses to obtain `(2 + 3) * x` changes the root of the tree to a multiplication.

The parser will need to account for operator precedence and grouping while retaining enough information to report where an invalid expression first becomes apparent.