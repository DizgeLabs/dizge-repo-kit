use std::process::Command;

#[test]
fn prints_a_greeting() {
    let output = Command::new(env!("CARGO_BIN_EXE_hello")).output();
    assert_eq!(output.expect("hello runs").stdout, b"Hello, world!\n");
}
