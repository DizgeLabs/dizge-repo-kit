use dizge_repo_kit::Repository;

#[test]
fn test_runs_every_layer() {
    let output = Repository::create().run("task test").expect("should pass");
    assert!(output.contains("greets_by_name"), "{output}");
    assert!(output.contains("prints_a_greeting"), "{output}");
}

#[test]
fn a_failing_integration_test_fails_only_its_layer() {
    let repository = Repository::create();
    repository.replace("crates/hello/src/main.rs", "world", "moon");

    repository.run("task test:unit").expect("should pass");
    repository
        .run("task test:integration")
        .expect_err("should fail");
    repository.run("task test").expect_err("should fail");
}

#[test]
fn a_wrong_doc_example_fails_the_unit_tests() {
    let repository = Repository::create();
    repository.replace("crates/greeting/src/lib.rs", "\"Hello, Ada!\"", "\"Bye!\"");
    repository.run("task test:unit").expect_err("should fail");
}

#[test]
fn a_missing_layer_is_an_error() {
    let output = Repository::create()
        .run("task test:e2e")
        .expect_err("should fail");
    assert!(output.contains("no test target named `e2e`"), "{output}");
}

#[test]
fn low_coverage_fails_the_unit_tests() {
    let repository = Repository::create();
    repository
        .run("task test:unit COV_MIN=10")
        .expect("should pass");
    repository
        .run("task test:unit COV_MIN=100")
        .expect_err("should fail");
}
