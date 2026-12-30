use dizge_repo_kit::Repository;

#[test]
fn check_accepts_the_workspace() {
    Repository::create().run("task check").expect("should pass");
}

#[test]
fn lint_shows_all_problems_at_once() {
    let repository = Repository::create();
    let main = "fn main() { std::env::args().next().unwrap(); }";
    repository.write("crates/hello/src/main.rs", main);
    repository.replace("crates/greeting/Cargo.toml", "[\"loud\"]", "[]");
    repository.write("crates/greeting/tests/e2e/greeting.rs", "");

    let output = repository.run("task lint").expect_err("should fail");

    for problem in [
        "Diff in",
        "used `unwrap()`",
        "cannot find function `shout`",
        "crates/greeting/tests/e2e has no main.rs",
    ] {
        assert!(output.contains(problem), "{problem} is not in:\n{output}");
    }
}

#[test]
fn lint_rules_win_over_the_manifest() {
    let repository = Repository::create();
    let main = "fn main() {\n    std::env::args().next().unwrap();\n}\n";
    repository.write("crates/hello/src/main.rs", main);
    let allow = "[lints.clippy]\nunwrap_used = \"allow\"\n\n[dependencies]";
    repository.replace("crates/hello/Cargo.toml", "[dependencies]", allow);

    let output = repository.run("task lint").expect_err("should fail");
    assert!(output.contains("used `unwrap()`"), "{output}");
}

#[test]
fn fmt_fixes_and_formats() {
    let repository = Repository::create();
    repository.write("crates/hello/src/main.rs", "fn main() { return; }");

    repository.run("task fmt").expect("should pass");

    assert_eq!(
        repository.read("crates/hello/src/main.rs"),
        "fn main() {}\n"
    );
}

#[test]
fn lint_refuses_a_warning_in_a_single_feature() {
    let repository = Repository::create();
    // Only the feature `twice` uses it, so with `loud` alone it is dead code.
    repository.replace("crates/greeting/src/lib.rs", "pub fn shout(", "fn shout(");

    let output = repository.run("task lint").expect_err("should fail");
    assert!(output.contains("`shout` is never used"), "{output}");
}

#[test]
fn lint_refuses_a_broken_link_in_the_documentation() {
    let repository = Repository::create();
    repository.replace("crates/greeting/src/lib.rs", "by name.", "by [`Name`].");

    let output = repository.run("task lint").expect_err("should fail");
    assert!(output.contains("unresolved link to `Name`"), "{output}");
}

#[test]
fn lint_accepts_an_async_method_that_awaits_nothing() {
    let repository = Repository::create();
    let main = r#"trait Greet {
    fn greet(&self) -> impl Future<Output = u32> + Send;
}

struct Silent;

impl Greet for Silent {
    async fn greet(&self) -> u32 {
        0
    }
}

fn main() {
    drop(greeting::greet("Ada"));
    drop(Silent.greet());
}
"#;
    repository.write("crates/hello/src/main.rs", main);

    repository.run("task lint").expect("should pass");
}
