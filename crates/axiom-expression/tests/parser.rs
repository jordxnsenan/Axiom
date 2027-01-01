use axiom_expression::{Expression, ParseError, parse_expression};

#[test]
fn powers_bind_before_products_and_sums() -> Result<(), ParseError> {
    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let term = Expression::product(Expression::integer(3), square);
    let expected = Expression::sum(Expression::integer(2), term);

    assert_eq!(parse_expression("2 + 3*x^2")?, expected);
    assert_eq!(parse_expression("2 + 3x^2")?, expected);

    Ok(())
}

#[test]
fn subtraction_groups_left_and_powers_group_right() -> Result<(), ParseError> {
    let difference = Expression::difference(Expression::integer(10), Expression::integer(3));
    let exponent = Expression::power(Expression::integer(3), Expression::integer(2));

    assert_eq!(
        parse_expression("10-3-2")?,
        Expression::difference(difference, Expression::integer(2))
    );

    assert_eq!(
        parse_expression("2^3^2")?,
        Expression::power(Expression::integer(2), exponent)
    );

    Ok(())
}

#[test]
fn parentheses_change_which_expression_is_negated() -> Result<(), ParseError> {
    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let negative_base = Expression::negate(Expression::variable("x"));

    assert_eq!(parse_expression("-x^2")?, Expression::negate(square));

    assert_eq!(
        parse_expression("(-x)^2")?,
        Expression::power(negative_base, Expression::integer(2))
    );

    Ok(())
}

#[test]
fn accepts_signs_at_the_start_of_an_operand() -> Result<(), ParseError> {
    let exponent = Expression::negate(Expression::integer(3));

    assert_eq!(
        parse_expression("+2^-3")?,
        Expression::power(Expression::integer(2), exponent)
    );

    assert_eq!(
        parse_expression("--x")?,
        Expression::negate(Expression::negate(Expression::variable("x")))
    );

    Ok(())
}

#[test]
fn implicit_multiplication_has_the_same_precedence_as_division() -> Result<(), ParseError> {
    let quotient = Expression::quotient(Expression::integer(2), Expression::integer(3));

    assert_eq!(
        parse_expression("2/3x")?,
        Expression::product(quotient, Expression::variable("x"))
    );

    assert_ne!(parse_expression("2/3x")?, parse_expression("2/(3x)")?);

    Ok(())
}

#[test]
fn parses_nested_sine_and_preserves_unevaluated_division() -> Result<(), ParseError> {
    let nested = Expression::sine(Expression::sine(Expression::variable("theta")));
    let term = Expression::product(Expression::integer(3), nested);
    let quotient = Expression::quotient(Expression::integer(1), Expression::integer(0));

    assert_eq!(
        parse_expression("3sin(sin(theta)) - 1/0")?,
        Expression::difference(term, quotient)
    );

    Ok(())
}

#[test]
fn reports_syntax_errors_at_the_offending_token_or_end_of_input() {
    for (input, expected) in [
        ("", ParseError::ExpectedOperand { span: 0..0 }),
        ("2 + * x", ParseError::ExpectedOperand { span: 4..5 }),
        ("x +\u{2003}", ParseError::ExpectedOperand { span: 6..6 }),
        ("(x", ParseError::ExpectedClosingParenthesis { span: 2..2 }),
        ("x)", ParseError::UnmatchedClosingParenthesis { span: 1..2 }),
        ("2 3", ParseError::UnexpectedTrailingToken { span: 2..3 }),
        (
            "sin x",
            ParseError::ExpectedOpeningParenthesis { span: 4..5 },
        ),
        ("sin()", ParseError::ExpectedOperand { span: 4..5 }),
        (
            "sni(x)",
            ParseError::UnknownFunction {
                name: "sni".into(),
                span: 0..3,
            },
        ),
    ] {
        assert_eq!(parse_expression(input), Err(expected), "input: {input:?}");
    }
}

#[test]
fn parses_the_complete_expression_from_issue_12() -> Result<(), ParseError> {
    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let term = Expression::product(Expression::integer(3), square);
    let sine = Expression::sine(Expression::variable("x"));
    let fraction = Expression::quotient(Expression::integer(2), Expression::integer(9));

    let expected = Expression::difference(Expression::sum(term, sine), fraction);

    assert_eq!(parse_expression("3x^2 + sin(x) - 2/9")?, expected);

    Ok(())
}

#[test]
fn preserves_tokenizer_errors() {
    let input = "x + ∫";
    let error = axiom_expression::tokenize(input).unwrap_err();

    assert_eq!(
        parse_expression(input),
        Err(ParseError::Tokenization(error))
    );
}

#[test]
fn groups_every_pair_of_binary_operators() -> Result<(), ParseError> {
    type BinaryOperation = fn(Expression, Expression) -> Expression;

    // The last column lists operators that belong inside the right operand.
    let operators: [(char, BinaryOperation, &str); 5] = [
        ('+', Expression::sum, "*/^"),
        ('-', Expression::difference, "*/^"),
        ('*', Expression::product, "^"),
        ('/', Expression::quotient, "^"),
        ('^', Expression::power, "^"),
    ];

    for (first, combine_first, right_operators) in operators {
        for (second, combine_second, _) in operators {
            let input = format!("a{first}b{second}c");

            let a = Expression::variable("a");
            let b = Expression::variable("b");
            let c = Expression::variable("c");

            let expected = if right_operators.contains(second) {
                combine_first(a, combine_second(b, c))
            } else {
                combine_second(combine_first(a, b), c)
            };

            assert_eq!(parse_expression(&input)?, expected, "{input}");
        }
    }

    Ok(())
}

#[test]
fn parentheses_override_precedence_and_associativity() -> Result<(), ParseError> {
    let sum = Expression::sum(Expression::integer(2), Expression::integer(3));

    let square = Expression::power(Expression::variable("x"), Expression::integer(2));

    assert_eq!(
        parse_expression("(2+3)*x")?,
        Expression::product(sum, Expression::variable("x"))
    );

    assert_eq!(
        parse_expression("(x^2)^3")?,
        Expression::power(square, Expression::integer(3))
    );

    Ok(())
}

#[test]
fn a_negative_exponent_can_contain_another_power() -> Result<(), ParseError> {
    let square = Expression::power(Expression::integer(3), Expression::integer(2));

    let expected = Expression::power(Expression::integer(2), Expression::negate(square));

    assert_eq!(parse_expression("2^-3^2")?, expected);

    Ok(())
}

#[test]
fn implicit_products_match_explicit_products() -> Result<(), ParseError> {
    for (implicit, explicit) in [
        ("3x", "3*x"),
        ("2(x+1)", "2*(x+1)"),
        ("(x+1)y", "(x+1)*y"),
        ("(x+1)(x-1)", "(x+1)*(x-1)"),
        ("sin(x)sin(y)", "sin(x)*sin(y)"),
        ("-2x^2", "(-2)*(x^2)"),
        ("x^2(x+1)", "(x^2)*(x+1)"),
    ] {
        assert_eq!(
            parse_expression(implicit)?,
            parse_expression(explicit)?,
            "{implicit}"
        );
    }

    Ok(())
}

// variable ownership
#[test]
fn parsed_names_outlive_the_input_and_preserve_case() -> Result<(), ParseError> {
    let expression = {
        let input = String::from("Theta - -xy");
        parse_expression(&input)?
    };

    let expected = Expression::difference(
        Expression::variable("Theta"),
        Expression::negate(Expression::variable("xy")),
    );

    assert_eq!(expression, expected);

    Ok(())
}

// preserve unevaluated operations
#[test]
fn parsing_preserves_unevaluated_operations() -> Result<(), ParseError> {
    let two = Expression::integer(2);
    let four = Expression::integer(4);

    assert_eq!(parse_expression("2/4")?, Expression::quotient(two, four));

    assert_eq!(
        parse_expression("-3")?,
        Expression::negate(Expression::integer(3))
    );

    assert_eq!(
        parse_expression("x-x")?,
        Expression::difference(Expression::variable("x"), Expression::variable("x"))
    );

    Ok(())
}

// integer literal boundaries
#[test]
fn integer_literals_follow_the_tokenizer_limits() -> Result<(), ParseError> {
    use axiom_expression::TokenizeError;

    assert_eq!(
        parse_expression(&i64::MAX.to_string())?,
        Expression::integer(i64::MAX)
    );

    let input = i64::MIN.to_string();

    let overflow = TokenizeError::IntegerOverflow {
        span: 1..input.len(),
    };

    assert_eq!(
        parse_expression(&input),
        Err(ParseError::Tokenization(overflow))
    );

    Ok(())
}

// missing operands and unmatched parentheses
#[test]
fn reports_missing_operands_and_unmatched_parentheses() {
    use ParseError::*;

    for (input, expected) in [
        (")", UnmatchedClosingParenthesis { span: 0..1 }),
        ("\u{2003})", UnmatchedClosingParenthesis { span: 3..4 }),
        ("(x))", UnmatchedClosingParenthesis { span: 3..4 }),
        ("()", ExpectedOperand { span: 1..2 }),
        ("x+)", ExpectedOperand { span: 2..3 }),
        ("(x+)", ExpectedOperand { span: 3..4 }),
        ("x^^2", ExpectedOperand { span: 2..3 }),
        ("x^-", ExpectedOperand { span: 3..3 }),
        ("sin((x) ", ExpectedClosingParenthesis { span: 8..8 }),
        (" \t\u{2003}", ExpectedOperand { span: 5..5 }),
    ] {
        assert_eq!(parse_expression(input), Err(expected), "{input:?}");
    }
}

// unsupported multiplication and function names
#[test]
fn rejects_unsupported_implicit_products_and_function_names() {
    use ParseError::*;

    for (input, expected) in [
        ("x2", UnexpectedTrailingToken { span: 1..2 }),
        ("x y", UnexpectedTrailingToken { span: 2..3 }),
        ("(x)2", UnexpectedTrailingToken { span: 3..4 }),
        ("sin", ExpectedOpeningParenthesis { span: 3..3 }),
        (
            "x(y)",
            UnknownFunction {
                name: "x".into(),
                span: 0..1,
            },
        ),
        (
            "sin(Cos(x))",
            UnknownFunction {
                name: "Cos".into(),
                span: 4..7,
            },
        ),
    ] {
        assert_eq!(parse_expression(input), Err(expected), "{input:?}");
    }
}
