use axiom_expression::Expression::{self, *};
use axiom_expression::{Rational, RationalError};

fn assert_fraction(numerator: i64, denominator: i64, expected: (i64, i64)) {
    let fraction = Rational::new(numerator, denominator).expect("fraction should fit");
    assert_eq!((fraction.numerator(), fraction.denominator()), expected);
}

fn fraction(numerator: i64, denominator: i64) -> Rational {
    Rational::new(numerator, denominator).expect("test inputs should form a valid fraction")
}

#[test]
fn reduces_fractions_and_normalizes_signs() {
    assert_fraction(12, 18, (2, 3));
    assert_fraction(-12, 18, (-2, 3));
    assert_fraction(12, -18, (-2, 3));
    assert_fraction(-12, -18, (2, 3));
}

#[test]
fn zero_always_reduces_to_zero_over_one() {
    assert_fraction(0, 17, (0, 1));
    assert_fraction(0, i64::MIN, (0, 1));
}

#[test]
fn rejects_zero_denominators() {
    assert_eq!(Rational::new(5, 0), Err(RationalError::ZeroDenominator));
    assert_eq!(Rational::new(0, 0), Err(RationalError::ZeroDenominator));
}

#[test]
fn compares_fractions_by_value() {
    let half = Rational::new(1, 2).unwrap();

    assert_eq!(half, Rational::new(-2, -4).unwrap());
    assert_ne!(half, Rational::new(1, 3).unwrap());
}

#[test]
fn reduces_before_checking_the_storage_range() {
    assert_fraction(i64::MIN, 1, (i64::MIN, 1));
    assert_fraction(i64::MIN, -2, (1_i64 << 62, 1));
    assert_fraction(2, i64::MIN, (-1, 1_i64 << 62));
    assert_fraction(i64::MIN, i64::MIN, (1, 1));
}

#[test]
fn reports_overflow_if_the_reduced_fraction_cannot_fit() {
    assert_eq!(Rational::new(i64::MIN, -1), Err(RationalError::Overflow));
    assert_eq!(Rational::new(1, i64::MIN), Err(RationalError::Overflow));
}

// checks standard arithmetic
#[test]
fn adds_and_subtracts_with_shared_denominator_factors() {
    let left = fraction(1, 6);
    let right = fraction(1, 4);

    assert_eq!(left.checked_add(right), Ok(fraction(5, 12)));
    assert_eq!(left.checked_sub(right), Ok(fraction(-1, 12)));
}

#[test]
fn multiplies_and_divides_signed_fractions() {
    let left = fraction(2, 3);
    let right = fraction(-9, 4);

    assert_eq!(left.checked_mul(right), Ok(fraction(-3, 2)));
    assert_eq!(left.checked_div(right), Ok(fraction(-8, 27)));
}

// checks division by zero
#[test]
fn rejects_division_by_a_zero_value() {
    let zero = fraction(0, 5);

    assert_eq!(
        fraction(1, 2).checked_div(zero),
        Err(RationalError::DivisionByZero)
    );

    assert_eq!(zero.checked_div(zero), Err(RationalError::DivisionByZero));
}

// checks integer boundary behaviour
#[test]
fn handles_the_smallest_numerator_without_negating_it_in_i64() {
    let minimum = fraction(i64::MIN, 1);

    assert_eq!(minimum.checked_sub(minimum), Ok(fraction(0, 1)));
    assert_eq!(minimum.checked_div(minimum), Ok(fraction(1, 1)));
}

#[test]
fn reduces_large_intermediate_values_before_narrowing() {
    let half_max = fraction(i64::MAX, 2);

    assert_eq!(half_max.checked_add(half_max), Ok(fraction(i64::MAX, 1)));

    let reciprocal = fraction(2, i64::MAX);

    assert_eq!(half_max.checked_mul(reciprocal), Ok(fraction(1, 1)));
}

// checks genuine arithmetic overflow
#[test]
fn reports_unrepresentable_numerators() {
    let maximum = fraction(i64::MAX, 1);
    let minimum = fraction(i64::MIN, 1);
    let one = fraction(1, 1);

    let overflow = Err(RationalError::Overflow);

    assert_eq!(maximum.checked_add(one), overflow);
    assert_eq!(minimum.checked_sub(one), overflow);
    assert_eq!(maximum.checked_mul(fraction(2, 1)), overflow);
    assert_eq!(minimum.checked_div(fraction(-1, 1)), overflow);
}

#[test]
fn reports_an_unrepresentable_denominator() {
    let tiny = fraction(1, i64::MAX);

    assert_eq!(
        tiny.checked_div(fraction(2, 1)),
        Err(RationalError::Overflow)
    );
}

// checks mathematical properties
#[test]
fn addition_and_subtraction_are_inverses_for_small_inputs() {
    for numerator in -10..=10 {
        for denominator in 1..=10 {
            let value = fraction(numerator, denominator);
            let offset = fraction(-3, 7);

            let sum = value.checked_add(offset).unwrap();

            assert_eq!(sum.checked_sub(offset), Ok(value));
        }
    }
}

#[test]
fn multiplication_and_division_are_inverses_for_nonzero_factors() {
    for numerator in -10..=10 {
        let value = fraction(numerator, 7);

        for factor_numerator in [-5, -1, 1, 5] {
            let factor = fraction(factor_numerator, 3);
            let product = value.checked_mul(factor).unwrap();

            assert_eq!(product.checked_div(factor), Ok(value));
        }
    }
}

#[test]
fn multiplication_distributes_over_addition() {
    for numerator in -10..=10 {
        let factor = fraction(numerator, 5);
        let left = fraction(2, 3);
        let right = fraction(-1, 4);

        let sum = left.checked_add(right).unwrap();
        let left_product = factor.checked_mul(left).unwrap();
        let right_product = factor.checked_mul(right).unwrap();

        assert_eq!(
            factor.checked_mul(sum).unwrap(),
            left_product.checked_add(right_product).unwrap()
        );
    }
}

#[test]
fn converting_an_integer_preserves_its_value() {
    for value in [i64::MIN, -1, 0, 1, i64::MAX] {
        let rational = Rational::from(value);

        assert_eq!(rational.numerator(), value);
        assert_eq!(rational.denominator(), 1);
    }
}

// confirms mathematical equivalence between normalized numerical constants carries through to expression equality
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

// checks preservation of symbolic division
#[test]
fn a_quotient_stays_distinct_from_a_rational_constant() {
    let quotient = Expression::quotient(Expression::integer(2), Expression::integer(9));
    let coefficient = Expression::rational(Rational::new(2, 9).unwrap());

    assert_ne!(quotient, coefficient);
}
