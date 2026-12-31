use std::fmt;
use std::ops::Range;
use std::str::CharIndices;

/// represents one part of an expression and its byte range in the original input
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token<'a> {
    pub kind: TokenKind<'a>,

    /// the start is inclusive and the end is exclusive
    pub span: Range<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind<'a> {
    Integer(i64),
    Identifier(&'a str),

    Plus,
    Minus,
    Star,
    Slash,
    Caret,

    LeftParenthesis,
    RightParenthesis,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenizeError {
    UnsupportedCharacter { character: char, span: Range<usize> },
    IntegerOverflow { span: Range<usize> },
}

/// splits an expression into tokens and records their UTF-8 byte ranges
///
/// identifiers borrow consecutive ASCII letters from the input. A sign is
/// always a separate token so the parser can distinguish negation from subtraction
///
/// # Errors
///
/// returns the first unsupported character or integer larger than `i64::MAX`
///
/// ```
/// use axiom_expression::{TokenKind, TokenizeError, tokenize};
///
/// let input = "2theta";
/// let tokens = tokenize(input)?;
///
/// assert_eq!(tokens[1].kind, TokenKind::Identifier("theta"));
/// assert_eq!(&input[tokens[1].span.clone()], "theta");
/// # Ok::<(), TokenizeError>(())
/// ```
pub fn tokenize(input: &str) -> Result<Vec<Token<'_>>, TokenizeError> {
    let mut characters = input.char_indices();
    let mut tokens = Vec::new();

    while let Some((start, character)) = characters.next() {
        let kind = match character {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '^' => TokenKind::Caret,
            '(' => TokenKind::LeftParenthesis,
            ')' => TokenKind::RightParenthesis,

            '0'..='9' => {
                consume_while(&mut characters, |next| next.is_ascii_digit());

                let span = start..characters.offset();

                let value = input[span.clone()]
                    .parse::<i64>()
                    .map_err(|_| TokenizeError::IntegerOverflow { span })?;

                TokenKind::Integer(value)
            }

            'a'..='z' | 'A'..='Z' => {
                consume_while(&mut characters, |next| next.is_ascii_alphabetic());

                TokenKind::Identifier(&input[start..characters.offset()])
            }

            whitespace if whitespace.is_whitespace() => continue,

            _ => {
                return Err(TokenizeError::UnsupportedCharacter {
                    character,
                    span: start..characters.offset(),
                });
            }
        };

        tokens.push(Token {
            kind,
            span: start..characters.offset(),
        });
    }

    Ok(tokens)
}

fn consume_while(characters: &mut CharIndices<'_>, matches: impl Fn(char) -> bool) {
    while characters.as_str().starts_with(&matches) {
        characters.next();
    }
}

impl fmt::Display for TokenizeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedCharacter { character, span } => {
                write!(
                    formatter,
                    "unsupported character {character:?} at bytes {span:?}"
                )
            }
            Self::IntegerOverflow { span } => {
                write!(formatter, "integer at bytes {span:?} exceeds i64::MAX")
            }
        }
    }
}

impl std::error::Error for TokenizeError {}
