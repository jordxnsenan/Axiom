use axiom_expression::{
    Expression::{self, *},
    Rational,
};

#[test]
fn builds_a_polynomial_term_plus_sine() {
    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let term = Expression::product(Expression::integer(3), square);
    let sine = Expression::sine(Expression::variable("theta"));
    let expression = Expression::sum(term, sine);

    let expected_square = Power(Box::new(Variable("x".into())), Box::new(Constant(2.into())));
    let expected_term = Multiply(Box::new(Constant(3.into())), Box::new(expected_square));
    let expected_sine = Sine(Box::new(Variable("theta".into())));

    let expected = Add(Box::new(expected_term), Box::new(expected_sine));

    assert_eq!(expression, expected);
}

#[test]
fn preserves_subtraction_in_the_denominator() {
    let denominator = Expression::difference(Expression::variable("x"), Expression::integer(1));
    let expression = Expression::quotient(Expression::integer(5), denominator);

    let expected_denominator =
        Subtract(Box::new(Variable("x".into())), Box::new(Constant(1.into())));
    let expected = Divide(Box::new(Constant(5.into())), Box::new(expected_denominator));

    assert_eq!(expression, expected);
}

#[test]
fn sum_preserves_operand_order() {
    let variable_first = Expression::sum(Expression::variable("x"), Expression::integer(2));
    let integer_first = Expression::sum(Expression::integer(2), Expression::variable("x"));

    assert_ne!(variable_first, integer_first);
}

#[test]
fn quotient_preserves_a_zero_denominator() {
    let quotient = Expression::quotient(Expression::integer(1), Expression::integer(0));
    let expected = Divide(Box::new(Constant(1.into())), Box::new(Constant(0.into())));

    assert_eq!(quotient, expected);
}

// negative fractional coefficients
#[test]
fn preserves_a_negative_coefficient_inside_sine() {
    let coefficient = Expression::rational(Rational::new(4, -6).unwrap());
    let argument = Expression::product(coefficient, Expression::variable("x"));
    let expression = Expression::sine(argument);

    let expected_coefficient = Constant(Rational::new(-2, 3).unwrap());

    let expected_argument = Multiply(
        Box::new(expected_coefficient),
        Box::new(Variable("x".into())),
    );

    assert_eq!(expression, Sine(Box::new(expected_argument)));
}

#[test]
fn finds_variables_in_a_quotient_with_fractional_constants() {
    let half = Expression::rational(Rational::new(1, 2).unwrap());
    let third = Expression::rational(Rational::new(1, 3).unwrap());

    let numerator = Expression::product(half, Expression::variable("x"));
    let denominator = Expression::difference(Expression::variable("y"), third);

    let quotient = Expression::quotient(numerator, denominator);

    assert!(quotient.contains_variable("x"));
    assert!(quotient.contains_variable("y"));
    assert!(!quotient.contains_variable("z"));
}

#[test]
fn a_zero_coefficient_preserves_the_variable_until_simplification() {
    let zero = Expression::rational(Rational::new(0, 7).unwrap());
    let product = Expression::product(zero, Expression::variable("x"));

    assert_ne!(product, Expression::integer(0));
    assert!(product.contains_variable("x"));
}

#[test]
fn equivalent_coefficients_produce_equal_constants() {
    let coefficient = Expression::rational(Rational::new(2, 9).unwrap());
    let equivalent = Expression::rational(Rational::new(-4, -18).unwrap());

    assert_eq!(coefficient, equivalent);

    assert_eq!(
        Expression::integer(2),
        Expression::rational(Rational::new(6, 3).unwrap())
    );
}

#[test]
fn fractional_coefficient_is_a_single_leaf_in_a_product() {
    let coefficient = Rational::new(2, 9).unwrap();

    let power = Expression::power(Expression::variable("x"), Expression::integer(9));

    let term = Expression::product(Expression::rational(coefficient), power.clone());

    assert_eq!(
        term,
        Multiply(Box::new(Constant(coefficient)), Box::new(power))
    );

    assert!(term.contains_variable("x"));
    assert!(!term.contains_variable("y"));
}

#[test]
fn a_quotient_stays_distinct_from_a_rational_constant() {
    let quotient = Expression::quotient(Expression::integer(2), Expression::integer(9));

    let coefficient = Expression::rational(Rational::new(2, 9).unwrap());

    assert_ne!(quotient, coefficient);
}

// unary negation

#[test]
fn negating_a_power_differs_from_negating_its_base() {
    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let negated_square = Expression::negate(square);

    let negative_base = Expression::negate(Expression::variable("x"));
    let square_of_negative = Expression::power(negative_base, Expression::integer(2));

    assert_ne!(negated_square, square_of_negative);
}

#[test]
fn preserves_negation_in_an_exponent() {
    let exponent = Expression::negate(Expression::integer(3));
    let power = Expression::power(Expression::variable("x"), exponent);

    let expected_exponent = Negate(Box::new(Constant(3.into())));
    let expected = Power(Box::new(Variable("x".into())), Box::new(expected_exponent));

    assert_eq!(power, expected);
}

#[test]
fn double_negation_preserves_both_operations() {
    let expression = Expression::negate(Expression::negate(Expression::variable("x")));

    let inner = Negate(Box::new(Variable("x".into())));
    assert_eq!(expression, Negate(Box::new(inner)));
}

#[test]
fn finds_variables_inside_a_negated_sum() {
    let sum = Expression::sum(Expression::variable("x"), Expression::variable("theta"));
    let expression = Expression::negate(sum);

    assert!(expression.contains_variable("x"));
    assert!(expression.contains_variable("theta"));
    assert!(!expression.contains_variable("y"));
}

#[test]
fn negating_the_smallest_integer_does_not_evaluate_it() {
    let expression = Expression::negate(Expression::integer(i64::MIN));

    assert_eq!(expression, Negate(Box::new(Constant(i64::MIN.into()))));
}
