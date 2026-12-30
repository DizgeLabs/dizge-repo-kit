use dizge_repo_kit::Repository;

#[test]
fn init_does_not_overwrite() {
    let repository = Repository::create();
    repository.write(".env.example", "PORT=\n");
    repository.run("task env:init").expect("should pass");
    assert_eq!(repository.read(".env"), "PORT=\n");

    repository.write(".env", "PORT=8000\n");
    repository
        .run("task --force env:init")
        .expect("should pass");
    assert_eq!(repository.read(".env"), "PORT=8000\n");
}

#[test]
fn check_names_missing_keys_but_no_values() {
    let repository = Repository::create();
    repository.write(".gitignore", ".env\n");
    repository.write(".env.example", "# The port\nPORT=\nTOKEN=\n");
    repository.write(".env", "PORT=8000\n");
    let output = repository.run("task env:check").expect_err("should fail");
    assert!(output.contains(".env has no TOKEN"), "{output}");
    assert!(!output.contains("8000"), "{output}");

    repository.write(".env", "PORT=8000\nTOKEN=secret\n");
    repository.run("task env:check").expect("should pass");
}

#[test]
fn check_refuses_an_env_file_git_can_see() {
    let repository = Repository::create();
    repository.write(".env.example", "PORT=\n");
    repository.write(".env", "PORT=8000\n");
    let output = repository.run("task env:check").expect_err("should fail");
    assert!(output.contains("git does not ignore .env"), "{output}");
}

#[test]
fn check_needs_both_files() {
    let repository = Repository::create();
    repository.write(".gitignore", ".env\n");
    repository.write(".env", "PORT=8000\n");
    let output = repository.run("task env:check").expect_err("should fail");
    assert!(output.contains("There is no .env.example"), "{output}");

    let repository = Repository::create();
    repository.write(".env.example", "# PORT=\n");
    let output = repository.run("task env:check").expect_err("should fail");
    assert!(output.contains("There is no .env,"), "{output}");
}

#[test]
fn check_reads_indented_keys() {
    let repository = Repository::create();
    repository.write(".gitignore", ".env\n");
    repository.write(".env.example", "  PORT=\n\tTOKEN=\n");
    repository.write(".env", "PORT=8000\n");
    let output = repository.run("task env:check").expect_err("should fail");
    assert!(output.contains(".env has no TOKEN"), "{output}");

    repository.write(".env", "  PORT=8000\n  TOKEN=secret\n");
    repository.run("task env:check").expect("should pass");
}

#[test]
fn check_reads_exported_keys() {
    let repository = Repository::create();
    repository.write(".gitignore", ".env\n");
    repository.write(".env.example", "export PORT=\nTOKEN=\n");
    repository.write(".env", "PORT = 8000\nexport TOKEN=secret\n");
    repository.run("task env:check").expect("should pass");
}
