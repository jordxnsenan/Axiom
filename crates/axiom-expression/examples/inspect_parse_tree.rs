use std::process::ExitCode;

use axiom_expression::{Expression, parse_expression};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();

    let [input] = arguments.as_slice() else {
        eprintln!("Usage: inspect_parse_tree \"<expression>\"");
        return ExitCode::FAILURE;
    };

    match parse_expression(input) {
        Ok(expression) => {
            println!("Input: {input:?}\n");
            print_tree(&expression, 0);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Input: {input:?}");
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn print_tree(expression: &Expression, depth: usize) {
    let indent = "  ".repeat(depth);

    let (operation, operands): (&str, &[&Expression]) = match expression {
        Expression::Constant(value) => {
            let numerator = value.numerator();
            let denominator = value.denominator();

            if denominator == 1 {
                println!("{indent}Constant({numerator})");
            } else {
                println!("{indent}Constant({numerator}/{denominator})");
            }

            return;
        }
        Expression::Variable(name) => {
            println!("{indent}Variable({name})");
            return;
        }
        Expression::Add(left, right) => ("Add", &[left, right]),
        Expression::Subtract(left, right) => ("Subtract", &[left, right]),
        Expression::Multiply(left, right) => ("Multiply", &[left, right]),
        Expression::Divide(left, right) => ("Divide", &[left, right]),
        Expression::Power(base, exponent) => ("Power", &[base, exponent]),
        Expression::Negate(operand) => ("Negate", &[operand]),
        Expression::Sine(argument) => ("Sine", &[argument]),
    };

    println!("{indent}{operation}");

    for operand in operands {
        print_tree(operand, depth + 1);
    }
}
