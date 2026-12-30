//! `cargo audit` downloads the list of known vulnerabilities.

use dizge_repo_kit::Repository;

const VULNERABLE: &str = r#"version = 4

[[package]]
name = "smallvec"
version = "1.6.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
"#;

#[test]
fn audit_names_a_known_vulnerability() {
    let repository = Repository::create();
    repository.run("task audit").expect("should pass");

    repository.write("Cargo.lock", VULNERABLE);
    let output = repository.run("task audit").expect_err("should fail");
    assert!(output.contains("RUSTSEC-2021-0003"), "{output}");
}
