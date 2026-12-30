# Changelog

What changed in each version, for the repositories that use the kit. The newest version is at the top.

A version is a git tag, and a repository stays on its tag until you change it. A change that can make a
repository fail its checks begins with **Breaking**.

## [0.0.4] - 2026-12-31

### Changed

- `task lint` accepts an `async fn` without `.await` in the implementation of a trait. The trait asks for the
  `async`, so there is nothing to fix.

## [0.0.3] - 2026-12-30

### Added

- `release.yml` publishes the crates of a repository on crates.io, adds the git tag and opens the GitHub
  release. [Release](README.md#release) in the README says how to set it up.

## [0.0.2] - 2026-12-30

Run `task tools` again after you move to this version. It installs `cargo-audit`.

### Added

- `task audit` looks for known vulnerabilities in the dependencies. `rust.yml` runs it too, so CI can fail
  without a change in your code, when a new vulnerability becomes known.

### Changed

- **Breaking:** `task lint` refuses every warning of Cargo, such as one about a dependency that is not used.
- **Breaking:** `task lint` refuses a warning that appears only when a single feature is on.
- **Breaking:** `task lint` checks the documentation in the code, and refuses a broken link.

## [0.0.1] - 2026-12-30

The first version.

### Added

- The tasks for Rust repositories in `rust.yml`: lint, tests in three layers, `.env` and Docker.
- `rust.yml`, the CI workflow that runs lint and the tests of a Rust repository.
- `node.yml`, the CI workflow for Node.js: lint, types, build, and the tests on each Node.js version.
- `secrets.yml`, the CI workflow that looks for passwords, tokens and keys in every commit.

[0.0.4]: https://github.com/DizgeLabs/dizge-repo-kit/releases/tag/v0.0.4
[0.0.3]: https://github.com/DizgeLabs/dizge-repo-kit/releases/tag/v0.0.3
[0.0.2]: https://github.com/DizgeLabs/dizge-repo-kit/releases/tag/v0.0.2
[0.0.1]: https://github.com/DizgeLabs/dizge-repo-kit/releases/tag/v0.0.1
