use std::ops::Range;

use super::ParseError;
use crate::{Token, TokenKind};

pub(super) struct TokenCursor<'tokens, 'input> {
    remaining: &'tokens [Token<'input>],
    previous: Option<&'tokens Token<'input>>,
    input_len: usize,
}

impl<'tokens, 'input> TokenCursor<'tokens, 'input> {
    pub(super) fn new(tokens: &'tokens [Token<'input>], input: &'input str) -> Self {
        Self {
            remaining: tokens,
            previous: None,
            input_len: input.len(),
        }
    }

    pub(super) fn current(&self) -> Option<&'tokens Token<'input>> {
        self.remaining.first()
    }

    pub(super) fn previous(&self) -> Option<&'tokens Token<'input>> {
        self.previous
    }

    pub(super) fn advance(&mut self) -> Option<&'tokens Token<'input>> {
        let (current, remaining) = self.remaining.split_first()?;

        self.remaining = remaining;
        self.previous = Some(current);

        Some(current)
    }

    pub(super) fn current_span(&self) -> Range<usize> {
        match self.current() {
            Some(token) => token.span.clone(),
            None => self.input_len..self.input_len,
        }
    }

    pub(super) fn expect_closing_parenthesis(&mut self) -> Result<(), ParseError> {
        if self
            .current()
            .is_some_and(|token| token.kind == TokenKind::RightParenthesis)
        {
            self.advance();
            Ok(())
        } else {
            Err(ParseError::ExpectedClosingParenthesis {
                span: self.current_span(),
            })
        }
    }

    pub(super) fn expect_end(&self) -> Result<(), ParseError> {
        let Some(token) = self.current() else {
            return Ok(());
        };

        let span = token.span.clone();

        match token.kind {
            TokenKind::RightParenthesis => Err(ParseError::UnmatchedClosingParenthesis { span }),
            _ => Err(ParseError::UnexpectedTrailingToken { span }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokenize;

    #[test]
    fn inspecting_a_token_does_not_consume_it() {
        let input = "3x";
        let tokens = tokenize(input).unwrap();
        let mut cursor = TokenCursor::new(&tokens, input);

        assert_eq!(cursor.previous(), None);
        assert_eq!(cursor.current(), Some(&tokens[0]));
        assert_eq!(cursor.advance(), Some(&tokens[0]));
        assert_eq!(cursor.previous(), Some(&tokens[0]));
        assert_eq!(cursor.current(), Some(&tokens[1]));
    }

    #[test]
    fn advancing_past_the_end_preserves_the_last_token() {
        let input = "x";
        let tokens = tokenize(input).unwrap();
        let mut cursor = TokenCursor::new(&tokens, input);

        cursor.advance();

        assert_eq!(cursor.advance(), None);
        assert_eq!(cursor.previous(), Some(&tokens[0]));
        assert_eq!(cursor.expect_end(), Ok(()));
    }

    #[test]
    fn empty_and_whitespace_only_inputs_start_at_the_end() {
        for input in ["", " \t\u{2003}"] {
            let tokens = tokenize(input).unwrap();
            let cursor = TokenCursor::new(&tokens, input);

            assert_eq!(cursor.current(), None);
            assert_eq!(cursor.current_span(), input.len()..input.len());
        }
    }

    #[test]
    fn closing_parenthesis_consumes_exactly_one_token() {
        let input = "))";
        let tokens = tokenize(input).unwrap();
        let mut cursor = TokenCursor::new(&tokens, input);

        assert_eq!(cursor.expect_closing_parenthesis(), Ok(()));
        assert_eq!(cursor.current_span(), 1..2);
    }

    #[test]
    fn missing_parenthesis_points_past_trailing_whitespace() {
        let input = "(x\u{2003}";
        let tokens = tokenize(input).unwrap();
        let mut cursor = TokenCursor::new(&tokens, input);

        cursor.advance();
        cursor.advance();

        assert_eq!(
            cursor.expect_closing_parenthesis(),
            Err(ParseError::ExpectedClosingParenthesis { span: 5..5 })
        );
    }

    #[test]
    fn failed_expectation_leaves_the_unexpected_token_in_place() {
        let input = "(x 2";
        let tokens = tokenize(input).unwrap();
        let mut cursor = TokenCursor::new(&tokens, input);

        cursor.advance();
        cursor.advance();

        assert_eq!(
            cursor.expect_closing_parenthesis(),
            Err(ParseError::ExpectedClosingParenthesis { span: 3..4 })
        );

        assert_eq!(cursor.current(), Some(&tokens[2]));
    }

    #[test]
    fn distinguishes_unmatched_parentheses_from_other_trailing_tokens() {
        for (input, expected) in [
            ("x)", ParseError::UnmatchedClosingParenthesis { span: 1..2 }),
            ("2 3", ParseError::UnexpectedTrailingToken { span: 2..3 }),
        ] {
            let tokens = tokenize(input).unwrap();
            let mut cursor = TokenCursor::new(&tokens, input);

            cursor.advance();

            assert_eq!(cursor.expect_end(), Err(expected));
        }
    }
}
