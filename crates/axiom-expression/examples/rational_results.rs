//! batch interface for scripts/verify_rationals.py
//! provides a way for the python verification script to communicate with the Rust mathematical engine
//! each line describes one or two fractions

use axiom_expression::{Rational, RationalError};
use std::error::Error;
use std::io::{self, BufRead, Write};

fn format_result(result: Result<Rational, RationalError>) -> String {
    match result {
        Ok(value) => format!("{}/{}", value.numerator(), value.denominator()),
        Err(RationalError::ZeroDenominator) => "zero_denominator".into(),
        Err(RationalError::DivisionByZero) => "division_by_zero".into(),
        Err(RationalError::Overflow) => "overflow".into(),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut output = io::BufWriter::new(io::stdout().lock());

    for line in io::stdin().lock().lines() {
        let numbers = line?
            .split_whitespace()
            .map(str::parse::<i64>)
            .collect::<Result<Vec<_>, _>>()?;

        match numbers[..] {
            [numerator, denominator] => {
                let result = Rational::new(numerator, denominator);
                writeln!(output, "{}", format_result(result))?;
            }
            [a, b, c, d] => {
                let left = Rational::new(a, b)?;
                let right = Rational::new(c, d)?;

                writeln!(
                    output,
                    "{} {} {} {}",
                    format_result(left.checked_add(right)),
                    format_result(left.checked_sub(right)),
                    format_result(left.checked_mul(right)),
                    format_result(left.checked_div(right))
                )?;
            }
            _ => {
                return Err("expected one or two numerator-denominator pairs".into());
            }
        }
    }

    output.flush()?;
    Ok(())
}
