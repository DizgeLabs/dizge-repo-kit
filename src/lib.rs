//! Test support: a temporary repository to run the tasks in.

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use tempfile::TempDir;

/// A git repository with the crates of `tests/workspace` and the tasks of `rust.yml`.
///
/// It is deleted when dropped.
#[derive(Debug)]
pub struct Repository {
    folder: TempDir,
}

impl Repository {
    #[must_use]
    pub fn create() -> Self {
        let folder = TempDir::new().expect("a temporary folder");
        // Cargo runs the tests in the root of this repository.
        let copy = Command::new("cp")
            .args(["-r", "tests/workspace/.", "rust.yml"])
            .arg(folder.path())
            .status();
        assert!(copy.expect("cp should start").success());

        let repository = Self { folder };
        repository.run("git init --quiet").expect("should pass");
        repository
    }

    #[must_use]
    pub fn read(&self, file: &str) -> String {
        fs::read_to_string(self.path(file)).expect(file)
    }

    pub fn write(&self, file: &str, text: &str) {
        let path = self.path(file);
        fs::create_dir_all(path.parent().expect(file)).expect(file);
        fs::write(path, text).expect(file);
    }

    pub fn replace(&self, file: &str, old: &str, new: &str) {
        let text = self.read(file);
        assert!(text.contains(old), "{file} does not contain {old:?}");
        self.write(file, &text.replace(old, new));
    }

    /// Runs a command and returns what it printed: `Ok` if it succeeded, `Err` if it failed.
    pub fn run(&self, command: &str) -> Result<String, String> {
        let mut words = command.split(' ');
        // Cargo sets variables for the tests that would change what the command does.
        let variables = ["HOME", "PATH"].map(|name| (name, std::env::var(name).expect(name)));
        let output = Command::new(words.next().expect("a program"))
            .args(words)
            .current_dir(&self.folder)
            .env_clear()
            .envs(variables)
            .output()
            .expect(command);
        let printed = [output.stdout, output.stderr].concat();
        let printed = String::from_utf8_lossy(&printed).into_owned();
        if output.status.success() {
            Ok(printed)
        } else {
            Err(printed)
        }
    }

    fn path(&self, file: &str) -> PathBuf {
        self.folder.path().join(file)
    }
}
