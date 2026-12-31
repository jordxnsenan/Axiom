use super::cursor::TokenCursor;
use crate::TokenKind;

const SUM: u8 = 10;
const PRODUCT: u8 = 20;
const PREFIX_SIGN: u8 = 30;
const POWER: u8 = 40;

pub(super) fn prefix_binding_power(kind: TokenKind<'_>) -> Option<u8> {
    match kind {
        TokenKind::Plus | TokenKind::Minus => Some(PREFIX_SIGN),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum InfixOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
    Power,
}

impl InfixOperator {
    fn left_binding_power(self) -> u8 {
        match self {
            Self::Add | Self::Subtract => SUM,
            Self::Multiply | Self::Divide => PRODUCT,
            Self::Power => POWER,
        }
    }

    pub(super) fn right_binding_power(self) -> u8 {
        let precedence = self.left_binding_power();

        match self {
            Self::Power => precedence,
            _ => precedence + 1,
        }
    }

    fn from_token(kind: TokenKind<'_>) -> Option<Self> {
        match kind {
            TokenKind::Plus => Some(Self::Add),
            TokenKind::Minus => Some(Self::Subtract),
            TokenKind::Star => Some(Self::Multiply),
            TokenKind::Slash => Some(Self::Divide),
            TokenKind::Caret => Some(Self::Power),
            _ => None,
        }
    }
}

fn implies_multiplication(left: TokenKind<'_>, right: TokenKind<'_>) -> bool {
    matches!(left, TokenKind::Integer(_) | TokenKind::RightParenthesis)
        && matches!(right, TokenKind::Identifier(_) | TokenKind::LeftParenthesis)
}

/// Call only after parsing a left operand. An implicit product leaves the
/// first token of the right operand in place.
pub(super) fn take_infix_operator(
    cursor: &mut TokenCursor<'_, '_>,
    minimum_binding_power: u8,
) -> Option<InfixOperator> {
    let current = cursor.current()?.kind;
    let explicit = InfixOperator::from_token(current);

    let operator = match explicit {
        Some(operator) => operator,
        None if implies_multiplication(cursor.previous()?.kind, current) => InfixOperator::Multiply,
        None => return None,
    };

    if operator.left_binding_power() < minimum_binding_power {
        return None;
    }

    if explicit.is_some() {
        cursor.advance();
    }

    Some(operator)
}

#[cfg(test)]
mod tests {
    use super::InfixOperator::*;
    use super::*;
    use crate::TokenKind::*;
    use crate::tokenize;

    // Return the operator and the next unread token so each test can check both.
    fn operator_after(
        input: &str,
        tokens_consumed: usize,
        minimum: u8,
    ) -> (Option<InfixOperator>, Option<TokenKind<'_>>) {
        let tokens = tokenize(input).unwrap();
        let mut cursor = TokenCursor::new(&tokens, input);

        for _ in 0..tokens_consumed {
            cursor.advance().unwrap();
        }

        let operator = take_infix_operator(&mut cursor, minimum);
        let next = cursor.current().map(|token| token.kind);

        (operator, next)
    }

    #[test]
    fn binding_powers_match_the_grammar() {
        for (operator, left, right) in [
            (Add, 10, 11),
            (Subtract, 10, 11),
            (Multiply, 20, 21),
            (Divide, 20, 21),
            (Power, 40, 40),
        ] {
            assert_eq!(operator.left_binding_power(), left);
            assert_eq!(operator.right_binding_power(), right);
        }

        assert_eq!(prefix_binding_power(Plus), Some(30));
        assert_eq!(prefix_binding_power(Minus), Some(30));
        assert_eq!(prefix_binding_power(Star), None);
    }

    #[test]
    fn explicit_operators_consume_only_the_operator() {
        for (input, expected) in [
            ("x+y", Add),
            ("x-y", Subtract),
            ("x*y", Multiply),
            ("x/y", Divide),
            ("x^y", Power),
        ] {
            assert_eq!(
                operator_after(input, 1, 0),
                (Some(expected), Some(Identifier("y")))
            );
        }
    }

    #[test]
    fn products_bind_more_tightly_than_sums() {
        let minimum = Add.right_binding_power();

        assert_eq!(
            operator_after("2+3*x", 3, minimum),
            (Some(Multiply), Some(Identifier("x")))
        );

        let minimum = Multiply.right_binding_power();

        assert_eq!(operator_after("2*3+x", 3, minimum), (None, Some(Plus)));
    }

    #[test]
    fn subtraction_groups_left_and_powers_group_right() {
        let difference = operator_after("10-3-2", 3, Subtract.right_binding_power());
        let power = operator_after("2^3^2", 3, Power.right_binding_power());

        assert_eq!(difference, (None, Some(Minus)));
        assert_eq!(power, (Some(Power), Some(Integer(2))));
    }

    #[test]
    fn prefix_signs_include_powers_but_stop_before_products() {
        let minimum = prefix_binding_power(Minus).unwrap();

        assert_eq!(
            operator_after("-x^2", 2, minimum),
            (Some(Power), Some(Integer(2)))
        );

        assert_eq!(operator_after("-x*2", 2, minimum), (None, Some(Star)));
    }

    #[test]
    fn a_power_leaves_a_negative_exponent_for_prefix_parsing() {
        let (operator, next) = operator_after("2^-3", 1, 0);

        assert_eq!(operator, Some(Power));
        assert_eq!(next, Some(Minus));
        assert_eq!(next.and_then(prefix_binding_power), Some(PREFIX_SIGN));
    }

    #[test]
    fn implicit_products_preserve_the_right_operand() {
        for (input, consumed, expected) in [
            ("3x", 1, Identifier("x")),
            ("2(x)", 1, LeftParenthesis),
            ("(x)y", 3, Identifier("y")),
            ("(x)(y)", 3, LeftParenthesis),
        ] {
            assert_eq!(
                operator_after(input, consumed, 0),
                (Some(Multiply), Some(expected))
            );
        }
    }

    #[test]
    fn implicit_multiplication_stays_outside_the_denominator() {
        let minimum = Divide.right_binding_power();
        let variable = Some(Identifier("x"));

        assert_eq!(operator_after("2/3x", 3, minimum), (None, variable));

        assert_eq!(operator_after("2/3x", 3, 0), (Some(Multiply), variable));
    }

    #[test]
    fn other_boundaries_do_not_imply_multiplication() {
        for input in ["2 3", "x y", "x2", "sin(x)", "x(y)", "x)", "x"] {
            let (operator, _) = operator_after(input, 1, 0);

            assert_eq!(operator, None, "unexpected operator in {input}");
        }
    }
}
