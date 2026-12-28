use axiom_expression::Expression;

fn main() {
    let square = Expression::power(Expression::variable("x"), Expression::integer(2));
    let term = Expression::product(Expression::integer(3), square);
    let sine = Expression::sine(Expression::variable("theta"));
    let expression = Expression::sum(term, sine);

    println!("Expression tree for 3x^2 + sin(theta)");
    println!("{expression:#?}");

    for name in std::env::args().skip(1) {
        println!("Contains {name}? {}", expression.contains_variable(&name));
    }
}
