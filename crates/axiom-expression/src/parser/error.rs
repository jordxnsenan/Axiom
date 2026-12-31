use std::fmt;
use std::ops::Range;

use crate::TokenizeError;

/// represents a failure while reading mathematical input or constructing its expression tree
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Tokenization(TokenizeError),
    ExpectedOperand { span: Range<usize> },
    ExpectedOpeningParenthesis { span: Range<usize> },
    ExpectedClosingParenthesis { span: Range<usize> },
    UnmatchedClosingParenthesis { span: Range<usize> },
    UnknownFunction { name: String, span: Range<usize> },
    UnexpectedTrailingToken { span: Range<usize> },
    RecursionLimitExceeded { span: Range<usize> },
    TreeHeightLimitExceeded { span: Range<usize> },
}

impl ParseError {
    /// returns the UTF-8 byte range of the error
    /// end of input has an empty range
    pub fn span(&self) -> &Range<usize> {
        match self {
            Self::Tokenization(TokenizeError::UnsupportedCharacter { span, .. })
            | Self::Tokenization(TokenizeError::IntegerOverflow { span })
            | Self::ExpectedOperand { span }
            | Self::ExpectedOpeningParenthesis { span }
            | Self::ExpectedClosingParenthesis { span }
            | Self::UnmatchedClosingParenthesis { span }
            | Self::UnknownFunction { span, .. }
            | Self::UnexpectedTrailingToken { span }
            | Self::RecursionLimitExceeded { span }
            | Self::TreeHeightLimitExceeded { span } => span,
        }
    }
}

impl From<TokenizeError> for ParseError {
    fn from(error: TokenizeError) -> Self {
        Self::Tokenization(error)
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tokenization(error) => return error.fmt(formatter),
            Self::ExpectedOperand { .. } => formatter.write_str("expected an operand"),
            Self::ExpectedOpeningParenthesis { .. } => formatter.write_str("expected '('"),
            Self::ExpectedClosingParenthesis { .. } => formatter.write_str("expected ')'"),
            Self::UnmatchedClosingParenthesis { .. } => formatter.write_str("unmatched ')'"),
            Self::UnknownFunction { name, .. } => write!(formatter, "unknown function '{name}'"),
            Self::UnexpectedTrailingToken { .. } => {
                formatter.write_str("unexpected trailing token")
            }
            Self::RecursionLimitExceeded { .. } => {
                formatter.write_str("parser recursion limit exceeded")
            }
            Self::TreeHeightLimitExceeded { .. } => {
                formatter.write_str("expression tree height limit exceeded")
            }
        }?;

        write!(formatter, " at bytes {:?}", self.span())
    }
}

impl std::error::Error for ParseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Tokenization(error) => Some(error),
            _ => None,
        }
    }
}
