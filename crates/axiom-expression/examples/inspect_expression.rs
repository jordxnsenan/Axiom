use axiom_expression::{Expression, Rational, RationalError};

fn main() -> Result<(), RationalError> {
    let variable_names: Vec<String> = std::env::args().skip(1).collect();

    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let term = Expression::product(Expression::integer(3), square);
    let sine = Expression::sine(Expression::variable("theta"));
    let sum = Expression::sum(term, sine);

    inspect_expression("3x^2 + sin(theta)", &sum, &variable_names);

    let coefficient = Expression::rational(Rational::new(2, 9)?);
    let power = Expression::power(Expression::variable("x"), Expression::integer(9));
    let fractional_term = Expression::product(coefficient, power);

    println!();
    inspect_expression("(2/9)x^9", &fractional_term, &variable_names);

    Ok(())
}

fn inspect_expression(label: &str, expression: &Expression, variable_names: &[String]) {
    println!("Expression tree for {label}");
    println!("{expression:#?}");

    for name in variable_names {
        println!("Contains {name}? {}", expression.contains_variable(name));
    }
}
