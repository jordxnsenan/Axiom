mod cursor;
mod error;
mod operator;

use std::ops::Range;

use crate::{Expression, TokenKind, tokenize};
use cursor::TokenCursor;
pub use error::ParseError;
use operator::{InfixOperator, prefix_binding_power, take_infix_operator};

// protects against excessive recursive parser calls
const MAX_PARSE_DEPTH: usize = 128;
// protects against excessively deep expression trees
const MAX_TREE_HEIGHT: usize = 256;

// a leaf has height one. the parser discards this metadata when it returns the tree
struct Subtree {
    expression: Expression,
    height: usize,
}

impl Subtree {
    fn leaf(expression: Expression) -> Self {
        Self {
            expression,
            height: 1,
        }
    }

    fn wrap(
        self,
        operation: fn(Expression) -> Expression,
        span: Range<usize>,
    ) -> Result<Self, ParseError> {
        let height = parent_height(self.height, span)?;

        Ok(Self {
            expression: operation(self.expression),
            height,
        })
    }
}

fn parent_height(child_height: usize, span: Range<usize>) -> Result<usize, ParseError> {
    if child_height >= MAX_TREE_HEIGHT {
        return Err(ParseError::TreeHeightLimitExceeded { span });
    }

    Ok(child_height + 1)
}

/// Parses one complete mathematical expression into an owned [`Expression`].
///
/// Powers group from the right and bind more tightly than a leading sign.
/// Implicit multiplication has the same precedence as `*` and `/`, so
/// `2/3x` means `(2/3)*x`. Use `2/(3x)` to put `x` in the denominator.
///
/// The parser leaves arithmetic unevaluated. For example, `2/9` produces
/// an [`Expression::Divide`] node with two integer operands.
///
/// # Examples
///
/// ```
/// use axiom_expression::{Expression, ParseError, parse_expression};
///
/// let square = Expression::power(Expression::variable("x"), Expression::integer(2));
/// let term = Expression::product(Expression::integer(3), square);
/// assert_eq!(parse_expression("3x^2")?, term);
/// # Ok::<(), ParseError>(())
/// ```
///
/// # Errors
///
/// Returns a [`ParseError`] if tokenization fails, the input is incomplete or
/// invalid, or the expression exceeds the recursion or tree height limit.
/// Use [`ParseError::span`] to locate the error in the original input.
pub fn parse_expression(input: &str) -> Result<Expression, ParseError> {
    let tokens = tokenize(input)?;
    let mut cursor = TokenCursor::new(&tokens, input);

    let root = parse_with_binding_power(&mut cursor, 0, 0)?;

    cursor.expect_end()?;

    Ok(root.expression)
}

fn parse_with_binding_power(
    cursor: &mut TokenCursor<'_, '_>,
    minimum_binding_power: u8,
    depth: usize,
) -> Result<Subtree, ParseError> {
    if depth > MAX_PARSE_DEPTH {
        return Err(ParseError::RecursionLimitExceeded {
            span: cursor.current_span(),
        });
    }

    let mut left = parse_operand(cursor, depth)?;

    loop {
        let span = cursor.current_span();

        let Some(operator) = take_infix_operator(cursor, minimum_binding_power) else {
            return Ok(left);
        };

        // the right binding power determines where the right operand ends
        let right = parse_with_binding_power(cursor, operator.right_binding_power(), depth + 1)?;

        let height = parent_height(left.height.max(right.height), span)?;

        let expression = match operator {
            InfixOperator::Add => Expression::sum(left.expression, right.expression),
            InfixOperator::Subtract => Expression::difference(left.expression, right.expression),
            InfixOperator::Multiply => Expression::product(left.expression, right.expression),
            InfixOperator::Divide => Expression::quotient(left.expression, right.expression),
            InfixOperator::Power => Expression::power(left.expression, right.expression),
        };

        left = Subtree { expression, height };
    }
}

fn parse_operand(cursor: &mut TokenCursor<'_, '_>, depth: usize) -> Result<Subtree, ParseError> {
    let starts_input = cursor.previous().is_none();

    let Some(token) = cursor.advance() else {
        return Err(ParseError::ExpectedOperand {
            span: cursor.current_span(),
        });
    };

    if let Some(minimum) = prefix_binding_power(token.kind) {
        let operand = parse_with_binding_power(cursor, minimum, depth + 1)?;

        return match token.kind {
            TokenKind::Minus => operand.wrap(Expression::negate, token.span.clone()),
            _ => Ok(operand),
        };
    }

    match token.kind {
        TokenKind::RightParenthesis if starts_input => {
            Err(ParseError::UnmatchedClosingParenthesis {
                span: token.span.clone(),
            })
        }
        TokenKind::Integer(value) => Ok(Subtree::leaf(Expression::integer(value))),
        TokenKind::LeftParenthesis => parse_group(cursor, depth),
        TokenKind::Identifier(name) => parse_identifier(cursor, name, token.span.clone(), depth),
        _ => Err(ParseError::ExpectedOperand {
            span: token.span.clone(),
        }),
    }
}

// the caller has already consumed the opening parenthesis
fn parse_group(cursor: &mut TokenCursor<'_, '_>, depth: usize) -> Result<Subtree, ParseError> {
    let expression = parse_with_binding_power(cursor, 0, depth + 1)?;

    cursor.expect_closing_parenthesis()?;

    Ok(expression)
}

fn parse_identifier(
    cursor: &mut TokenCursor<'_, '_>,
    name: &str,
    span: Range<usize>,
    depth: usize,
) -> Result<Subtree, ParseError> {
    let has_parenthesis = cursor
        .current()
        .is_some_and(|token| token.kind == TokenKind::LeftParenthesis);

    match (name, has_parenthesis) {
        ("sin", true) => {
            cursor.advance();

            let argument = parse_group(cursor, depth)?;

            argument.wrap(Expression::sine, span)
        }
        ("sin", false) => Err(ParseError::ExpectedOpeningParenthesis {
            span: cursor.current_span(),
        }),
        (_, true) => Err(ParseError::UnknownFunction {
            name: name.to_owned(),
            span,
        }),
        (_, false) => Ok(Subtree::leaf(Expression::variable(name))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_nesting_even_when_parentheses_add_no_nodes() {
        let nested = format!(
            "{}x{}",
            "(".repeat(MAX_PARSE_DEPTH),
            ")".repeat(MAX_PARSE_DEPTH)
        );

        assert_eq!(parse_expression(&nested), Ok(Expression::variable("x")));

        let too_deep = format!("({nested})");
        let start = MAX_PARSE_DEPTH + 1;

        assert_eq!(
            parse_expression(&too_deep),
            Err(ParseError::RecursionLimitExceeded {
                span: start..start + 1
            })
        );
    }

    #[test]
    fn limits_left_associative_trees_independently_of_recursion() {
        let sum = format!("1{}", "+1".repeat(MAX_TREE_HEIGHT - 1));

        assert!(parse_expression(&sum).is_ok());

        let start = sum.len();

        assert_eq!(
            parse_expression(&format!("{sum}+1")),
            Err(ParseError::TreeHeightLimitExceeded {
                span: start..start + 1
            })
        );
    }

    // recursive parsing paths
    #[test]
    fn recursive_operands_respect_the_depth_limit() {
        for (prefix, suffix) in [("-", ""), ("2^", ""), ("sin(", ")")] {
            let nested = format!(
                "{}x{}",
                prefix.repeat(MAX_PARSE_DEPTH),
                suffix.repeat(MAX_PARSE_DEPTH)
            );

            assert!(parse_expression(&nested).is_ok(), "{prefix}");

            let too_deep = format!("{prefix}{nested}{suffix}");
            let start = (MAX_PARSE_DEPTH + 1) * prefix.len();

            assert_eq!(
                parse_expression(&too_deep),
                Err(ParseError::RecursionLimitExceeded {
                    span: start..start + 1
                }),
                "{prefix}"
            );
        }
    }

    // expression tree height
    #[test]
    fn height_checks_include_unary_nodes_and_right_operands() {
        let sum = format!("1{}", "+1".repeat(MAX_TREE_HEIGHT - 1));

        for (input, span) in [
            (format!("-({sum})"), 0..1),
            (format!("sin({sum})"), 0..3),
            (format!("2*({sum})"), 1..2),
        ] {
            assert_eq!(
                parse_expression(&input),
                Err(ParseError::TreeHeightLimitExceeded { span })
            );
        }
    }
}
