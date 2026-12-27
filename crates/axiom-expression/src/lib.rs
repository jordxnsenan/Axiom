//! expression trees for symbolic mathematics

/// a mathematical expression. equality compares tree structure and operand order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Expression {
    Integer(i64),
    Variable(String),

    Add(Box<Expression>, Box<Expression>),
    Subtract(Box<Expression>, Box<Expression>),
    Multiply(Box<Expression>, Box<Expression>),
    Divide(Box<Expression>, Box<Expression>),
    Power(Box<Expression>, Box<Expression>),

    Sine(Box<Expression>),
}

impl Expression {
    /// checks whether a variable with this exact name occurs in the expression
    /// lookup is case-sensitive and follows the tree without simplifying it
    ///
    /// ```
    /// use axiom_expression::Expression::{Integer, Power, Variable};
    ///
    /// let expression = Power(Box::new(Integer(2)), Box::new(Variable("x".into())));
    ///
    /// assert!(expression.contains_variable("x"));
    /// assert!(!expression.contains_variable("X"));
    /// ```
    pub fn contains_variable(&self, name: &str) -> bool {
        match self {
            Self::Integer(_) => false,
            Self::Variable(variable_name) => variable_name == name,
            Self::Sine(argument) => argument.contains_variable(name),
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

        let expression = Subtract(Box::new(variable.clone()), Box::new(Integer(1)));

        let reversed = Subtract(Box::new(Integer(1)), Box::new(variable));

        assert_ne!(expression, reversed);
    }

    #[test]
    fn grouping_changes_the_tree() {
        let variable = Variable("x".into());

        let sum = Add(Box::new(variable.clone()), Box::new(Integer(1)));

        let square_of_sum = Power(Box::new(sum), Box::new(Integer(2)));

        let square = Power(Box::new(variable), Box::new(Integer(2)));

        let sum_with_square = Add(Box::new(square), Box::new(Integer(1)));

        assert_ne!(square_of_sum, sum_with_square);
    }

    #[test]
    fn integer_contains_no_variables() {
        assert!(!Integer(5).contains_variable("x"));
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
        let square = Power(Box::new(Variable("x".into())), Box::new(Integer(2)));
        let product = Multiply(Box::new(Integer(3)), Box::new(square));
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
        let quotient = Divide(Box::new(Integer(1)), Box::new(Variable("x".into())));

        assert!(quotient.contains_variable("x"));
        assert!(!quotient.contains_variable("y"));
    }
}
