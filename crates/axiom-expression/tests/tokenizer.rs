use std::ops::Range;

use axiom_expression::TokenKind::*;
use axiom_expression::{Token, TokenKind, TokenizeError, tokenize};

fn token(kind: TokenKind<'_>, span: Range<usize>) -> Token<'_> {
    Token { kind, span }
}

#[test]
fn preserves_token_order_and_byte_ranges() -> Result<(), TokenizeError> {
    assert_eq!(
        tokenize("3x^2 + sin(x) - 2/9")?,
        [
            token(Integer(3), 0..1),
            token(Identifier("x"), 1..2),
            token(Caret, 2..3),
            token(Integer(2), 3..4),
            token(Plus, 5..6),
            token(Identifier("sin"), 7..10),
            token(LeftParenthesis, 10..11),
            token(Identifier("x"), 11..12),
            token(RightParenthesis, 12..13),
            token(Minus, 14..15),
            token(Integer(2), 16..17),
            token(Slash, 17..18),
            token(Integer(9), 18..19),
        ]
    );

    Ok(())
}

#[test]
fn preserves_byte_offsets_across_whitespace() -> Result<(), TokenizeError> {
    assert_eq!(
        tokenize("12\u{2003}* theta")?,
        [
            token(Integer(12), 0..2),
            token(Star, 5..6),
            token(Identifier("theta"), 7..12),
        ]
    );

    Ok(())
}

#[test]
fn empty_input_produces_no_tokens() -> Result<(), TokenizeError> {
    assert!(tokenize("")?.is_empty());
    assert!(tokenize(" \t\n")?.is_empty());

    Ok(())
}

#[test]
fn reports_the_full_range_of_an_unsupported_character() {
    assert_eq!(
        tokenize("x ∫"),
        Err(TokenizeError::UnsupportedCharacter {
            character: '∫',
            span: 2..5,
        })
    );
}

#[test]
fn reports_the_full_range_of_an_oversized_integer() {
    assert_eq!(
        tokenize("x + 9223372036854775808"),
        Err(TokenizeError::IntegerOverflow { span: 4..23 })
    );
}

#[test]
fn whitespace_separates_tokens_without_merging_them() -> Result<(), TokenizeError> {
    fn token_kinds(input: &str) -> Result<Vec<TokenKind<'_>>, TokenizeError> {
        Ok(tokenize(input)?
            .into_iter()
            .map(|token| token.kind)
            .collect())
    }

    assert_eq!(
        token_kinds("\t12 \r\n*  theta +\n5 ")?,
        token_kinds("12*theta+5")?
    );

    assert_eq!(
        token_kinds("1 2 x y")?,
        [Integer(1), Integer(2), Identifier("x"), Identifier("y")]
    );

    Ok(())
}

#[test]
fn separates_identifiers_and_digits_without_changing_case() -> Result<(), TokenizeError> {
    assert_eq!(
        tokenize("Theta2x")?,
        [
            token(Identifier("Theta"), 0..5),
            token(Integer(2), 5..6),
            token(Identifier("x"), 6..7),
        ]
    );

    Ok(())
}

#[test]
fn keeps_signs_separate_and_preserves_leading_zeroes_in_the_span() -> Result<(), TokenizeError> {
    assert_eq!(
        tokenize("-0042")?,
        [token(Minus, 0..1), token(Integer(42), 1..5)]
    );

    Ok(())
}

#[test]
fn accepts_the_largest_supported_integer() -> Result<(), TokenizeError> {
    let input = i64::MAX.to_string();

    assert_eq!(
        tokenize(&input)?,
        [token(Integer(i64::MAX), 0..input.len())]
    );

    Ok(())
}

#[test]
fn overflow_covers_the_entire_literal_and_stops_at_the_operator() {
    let digits = "9".repeat(50_000);
    let input = format!("x+{digits}*2");

    assert_eq!(
        tokenize(&input),
        Err(TokenizeError::IntegerOverflow {
            span: 2..2 + digits.len()
        })
    );
}

#[test]
fn reports_the_first_unsupported_character() {
    assert_eq!(
        tokenize("2.5 + @"),
        Err(TokenizeError::UnsupportedCharacter {
            character: '.',
            span: 1..2,
        })
    );
}

#[test]
fn leaves_incomplete_expressions_for_the_parser() -> Result<(), TokenizeError> {
    assert_eq!(
        tokenize("(x+")?,
        [
            token(LeftParenthesis, 0..1),
            token(Identifier("x"), 1..2),
            token(Plus, 2..3),
        ]
    );

    Ok(())
}
