use std::process::Command;

#[test]
fn application_starts_successfully() {
    let application_output = Command::new(env!("CARGO_BIN_EXE_axiom"))
        .output()
        .expect("Failed to execute Axiom");

    assert!(
        application_output.status.success(),
        "Axiom did not exit successfully"
    );

    let standard_output =
        String::from_utf8(application_output.stdout).expect("Axiom produced invalid UTF-8 output");

    assert!(
        standard_output.contains("Axiom"),
        "Application output did not contain the application name"
    );
}
