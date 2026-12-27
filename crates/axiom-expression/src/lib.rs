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
}
