use std::fmt;

/// an exact fraction in lowest terms with a positive denominator
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rational {
    numerator: i64,
    denominator: i64,
}

/// errors that can occur when constructing a rational number or performing arithmetic
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RationalError {
    ZeroDenominator,
    DivisionByZero,
    Overflow,
}

impl fmt::Display for RationalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDenominator => formatter.write_str("denominator cannot be zero"),
            Self::DivisionByZero => formatter.write_str("cannot divide by zero"),
            Self::Overflow => formatter.write_str("reduced fraction exceeds the i64 range"),
        }
    }
}

impl std::error::Error for RationalError {}

impl From<i64> for Rational {
    fn from(value: i64) -> Self {
        Self {
            numerator: value,
            denominator: 1,
        }
    }
}

impl Rational {
    /// reduces a fraction and moves its sign to the numerator
    ///
    /// # Errors
    ///
    /// returns an error for a zero denominator or if the reduced fraction
    /// cannot be represented with two signed 64-bit integers
    pub fn new(numerator: i64, denominator: i64) -> Result<Self, RationalError> {
        Self::normalize(i128::from(numerator), i128::from(denominator))
    }

    /// adds two fractions and returns `Overflow` if the reduced result cannot fit
    pub fn checked_add(self, other: Self) -> Result<Self, RationalError> {
        let (left, right, denominator) = self.with_common_denominator(other);

        Self::normalize(left + right, denominator)
    }

    /// subtracts `other` from `self` and checks the reduced result for overflow
    pub fn checked_sub(self, other: Self) -> Result<Self, RationalError> {
        let (left, right, denominator) = self.with_common_denominator(other);

        Self::normalize(left - right, denominator)
    }

    /// multiplies two fractions and checks the reduced result for overflow
    pub fn checked_mul(self, other: Self) -> Result<Self, RationalError> {
        let numerator = i128::from(self.numerator) * i128::from(other.numerator);
        let denominator = i128::from(self.denominator) * i128::from(other.denominator);

        Self::normalize(numerator, denominator)
    }

    /// divides by `other`
    /// returns an error for division by zero or overflow
    pub fn checked_div(self, other: Self) -> Result<Self, RationalError> {
        if other.numerator == 0 {
            return Err(RationalError::DivisionByZero);
        }

        let numerator = i128::from(self.numerator) * i128::from(other.denominator);
        let denominator = i128::from(self.denominator) * i128::from(other.numerator);

        Self::normalize(numerator, denominator)
    }

    // returns both scaled numerators followed by the least common denominator
    fn with_common_denominator(self, other: Self) -> (i128, i128, i128) {
        let left_denominator = i128::from(self.denominator);
        let right_denominator = i128::from(other.denominator);

        let divisor = greatest_common_divisor(left_denominator, right_denominator);

        let left_scale = right_denominator / divisor;
        let right_scale = left_denominator / divisor;

        let left = i128::from(self.numerator) * left_scale;
        let right = i128::from(other.numerator) * right_scale;
        let denominator = left_denominator * left_scale;

        (left, right, denominator)
    }

    // each scaled numerator has magnitude below 2^126 so their sum and
    // difference fit in i128
    // only narrows to i64 after reducing the fraction
    fn normalize(mut numerator: i128, mut denominator: i128) -> Result<Self, RationalError> {
        if denominator == 0 {
            return Err(RationalError::ZeroDenominator);
        }

        if denominator < 0 {
            numerator = -numerator;
            denominator = -denominator;
        }

        let divisor = greatest_common_divisor(numerator.abs(), denominator);
        let reduced_numerator = numerator / divisor;
        let reduced_denominator = denominator / divisor;

        Ok(Self {
            numerator: i64::try_from(reduced_numerator).map_err(|_| RationalError::Overflow)?,
            denominator: i64::try_from(reduced_denominator).map_err(|_| RationalError::Overflow)?,
        })
    }

    /// returns the signed numerator in lowest terms
    pub fn numerator(&self) -> i64 {
        self.numerator
    }

    /// returns the positive denominator in lowest terms
    pub fn denominator(&self) -> i64 {
        self.denominator
    }
}

fn greatest_common_divisor(mut left: i128, mut right: i128) -> i128 {
    while right != 0 {
        let remainder = left % right;
        left = right;
        right = remainder;
    }

    left
}
