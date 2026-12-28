use axiom_expression::Expression::{self, *};

#[test]
fn builds_a_polynomial_term_plus_sine() {
    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let term = Expression::product(Expression::integer(3), square);
    let sine = Expression::sine(Expression::variable("theta"));
    let expression = Expression::sum(term, sine);

    let expected_square = Power(Box::new(Variable("x".into())), Box::new(Integer(2)));
    let expected_term = Multiply(Box::new(Integer(3)), Box::new(expected_square));
    let expected_sine = Sine(Box::new(Variable("theta".into())));

    let expected = Add(Box::new(expected_term), Box::new(expected_sine));

    assert_eq!(expression, expected);
}

#[test]
fn preserves_subtraction_in_the_denominator() {
    let denominator = Expression::difference(Expression::variable("x"), Expression::integer(1));
    let expression = Expression::quotient(Expression::integer(5), denominator);

    let expected_denominator = Subtract(Box::new(Variable("x".into())), Box::new(Integer(1)));
    let expected = Divide(Box::new(Integer(5)), Box::new(expected_denominator));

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
    let expected = Divide(Box::new(Integer(1)), Box::new(Integer(0)));

    assert_eq!(quotient, expected);
}
