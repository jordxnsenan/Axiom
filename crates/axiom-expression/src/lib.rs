//! Parse mathematical expressions into trees or build them with [`Expression`] constructors.

mod parser;
mod rational;
mod tokenizer;

pub use parser::{ParseError, parse_expression};
pub use rational::{Rational, RationalError};
pub use tokenizer::{Token, TokenKind, TokenizeError, tokenize};

/// a mathematical expression. equality compares tree structure and operand order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Constant(Rational),
    Variable(String),

    Add(Box<Expression>, Box<Expression>),
    Subtract(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
    Divide(Box<Expression>, Box<Expression>),
    Power(Box<Expression>, Box<Expression>),

    Negate(Box<Expression>),
    Sine(Box<Expression>),
}

impl Expression {
    /// creates a whole number with a denominator of one
    pub fn integer(value: i64) -> Self {
        Self::Constant(Rational::from(value))
    }

    /// stores an exact coefficient as a single constant
    ///
    /// ```
    /// use axiom_expression::{Expression, Rational, RationalError};
    ///
    /// let coefficient = Expression::rational(Rational::new(2, 9)?);
    /// assert!(!coefficient.contains_variable("x"));
    /// # Ok::<(), RationalError>(())
    /// ```
    pub fn rational(value: Rational) -> Self {
        Self::Constant(value)
    }

    /// creates variable with the supplied name
    pub fn variable(name: impl Into<String>) -> Self {
        Self::Variable(name.into())
    }

    /// builds `left + right`
    pub fn sum(left: Self, right: Self) -> Self {
        Self::Add(Box::new(left), Box::new(right))
    }

    /// builds `left - right`
    pub fn difference(left: Self, right: Self) -> Self {
        Self::Subtract(Box::new(left), Box::new(right))
    }

    /// builds `left * right`
    pub fn product(left: Self, right: Self) -> Self {
        Self::Multiply(Box::new(left), Box::new(right))
    }

    /// builds `numerator / denominator` without evaluating it
    pub fn quotient(numerator: Self, denominator: Self) -> Self {
        Self::Divide(Box::new(numerator), Box::new(denominator))
    }

    /// builds `base ^ exponent`
    pub fn power(base: Self, exponent: Self) -> Self {
        Self::Power(Box::new(base), Box::new(exponent))
    }

    /// builds `-operand` without evaluating or simplifying it
    ///
    /// ```
    /// use axiom_expression::Expression;
    ///
    /// let negated = Expression::negate(Expression::integer(3));
    /// let negative_constant = Expression::integer(-3);
    ///
    /// assert_ne!(negated, negative_constant);
    /// ```
    pub fn negate(operand: Self) -> Self {
        Self::Negate(Box::new(operand))
    }

    /// builds `sin(argument)`
    pub fn sine(argument: Self) -> Self {
        Self::Sine(Box::new(argument))
    }

    /// checks whether a variable with this exact name occurs in the expression
    ///
    /// lookup is case-sensitive and follows the tree without simplifying it
    ///
    /// ```
    /// use axiom_expression::Expression;
    ///
    /// let expression = Expression::power(Expression::Constant(2.into()), Expression::variable("x"));
    /// assert!(expression.contains_variable("x"));
    /// assert!(!expression.contains_variable("X"));
    /// ```
    pub fn contains_variable(&self, name: &str) -> bool {
        match self {
            Self::Constant(_) => false,
            Self::Variable(variable_name) => variable_name == name,
            Self::Negate(operand) | Self::Sine(operand) => operand.contains_variable(name),
            Self::Add(left, right)
            | Self::Subtract(left, right)
            | Self::Multiply(left, right)
            | Self::Divide(left, right)
            | Self::Power(left, right) => {
                left.contains_variable(name) || right.contains_variable(name)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Expression::*;

    #[test]
    fn subtraction_preserves_operand_order() {
        let variable = Variable("x".into());

        let expression = Subtract(Box::new(variable.clone()), Box::new(Constant(1.into())));

        let reversed = Subtract(Box::new(Constant(1.into())), Box::new(variable));

        assert_ne!(expression, reversed);
    }

    #[test]
    fn grouping_changes_the_tree() {
        let variable = Variable("x".into());

        let sum = Add(Box::new(variable.clone()), Box::new(Constant(1.into())));

        let square_of_sum = Power(Box::new(sum), Box::new(Constant(2.into())));

        let square = Power(Box::new(variable), Box::new(Constant(2.into())));

        let sum_with_square = Add(Box::new(square), Box::new(Constant(1.into())));

        assert_ne!(square_of_sum, sum_with_square);
    }

    #[test]
    fn integer_contains_no_variables() {
        assert!(!Constant(5.into()).contains_variable("x"));
    }

    #[test]
    fn variable_names_must_match_exactly() {
        let variable = Variable("theta".into());

        assert!(variable.contains_variable("theta"));
        assert!(!variable.contains_variable("Theta"));
        assert!(!variable.contains_variable("t"));
    }

    #[test]
    fn finds_variables_on_both_sides_of_a_sum() {
        let square = Power(Box::new(Variable("x".into())), Box::new(Constant(2.into())));
        let product = Multiply(Box::new(Constant(3.into())), Box::new(square));
        let sine = Sine(Box::new(Variable("theta".into())));
        let expression = Add(Box::new(product), Box::new(sine));

        assert!(expression.contains_variable("x"));
        assert!(expression.contains_variable("theta"));
        assert!(!expression.contains_variable("y"));
    }

    #[test]
    fn subtraction_does_not_cancel_variables_during_lookup() {
        let variable = Variable("x".into());
        let difference = Subtract(Box::new(variable.clone()), Box::new(variable));

        assert!(difference.contains_variable("x"));
    }

    #[test]
    fn finds_a_variable_in_the_denominator() {
        let quotient = Divide(Box::new(Constant(1.into())), Box::new(Variable("x".into())));

        assert!(quotient.contains_variable("x"));
        assert!(!quotient.contains_variable("y"));
    }
}
