use std::error::Error;

use axiom_expression::{ParseError, tokenize};

#[test]
fn tokenization_errors_keep_their_source_and_location() {
    let original = tokenize("x ∫").unwrap_err();
    let error = ParseError::from(original.clone());

    assert_eq!(error.span(), &(2..5));
    assert_eq!(error.to_string(), original.to_string());
    assert_eq!(error.source().unwrap().downcast_ref(), Some(&original));
}

#[test]
fn overflow_keeps_the_full_integer_range() {
    let error = ParseError::from(tokenize("x + 9223372036854775808").unwrap_err());

    assert_eq!(error.span(), &(4..23));
}

#[test]
fn unknown_function_errors_include_the_name_and_location() {
    let error = ParseError::UnknownFunction {
        name: "sni".into(),
        span: 0..3,
    };

    assert_eq!(error.to_string(), "unknown function 'sni' at bytes 0..3");
    assert!(error.source().is_none());
}
