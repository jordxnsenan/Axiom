use std::process::ExitCode;

use axiom_expression::{TokenizeError, tokenize};

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();

    let [input] = arguments.as_slice() else {
        eprintln!("Usage: inspect_tokens \"<expression>\"");
        return ExitCode::FAILURE;
    };

    match inspect_tokens(input) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Input: {input:?}");
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn inspect_tokens(input: &str) -> Result<(), TokenizeError> {
    let tokens = tokenize(input)?;

    println!("Input: {input:?}");

    if tokens.is_empty() {
        println!("No tokens found.");
        return Ok(());
    }

    println!();
    println!("{:<12} {:<12} Token", "Bytes", "Source");

    for token in tokens {
        let byte_range = format!("{:?}", token.span);
        let source = &input[token.span];

        println!("{byte_range:<12} {source:<12} {:?}", token.kind);
    }

    Ok(())
}
