# dizge-repo-kit

Shared CI workflows for the repositories of dizge, and shared tasks for the Rust ones. A repository
calls them in a few lines and gets the same checks as the others.

| Workflow | What it checks |
|---|---|
| `rust.yml` | Runs `task lint`, `task test` and `task audit` |
| `node.yml` | Lint, types, build, and tests on each Node.js version |
| `secrets.yml` | Passwords, tokens and keys, in every commit |

`release.yml` checks nothing: it publishes the crates of a repository on crates.io.

Before you move to a newer tag, read the [changelog](CHANGELOG.md).

## Rust setup

1. Install [Task](https://taskfile.dev) 3.54 or later.

2. Add a `Taskfile.yml`:

   ```yaml
   version: '3'

   includes:
     kit:
       taskfile: https://github.com/dizgelabs/dizge-repo-kit.git//rust.yml?ref=v0.0.3
       flatten: true
   ```

3. Install the Cargo tools. The first time, Task asks whether you trust the file from GitHub:

   ```bash
   task tools
   ```

4. Add `.github/workflows/ci.yml`:

   ```yaml
   name: ci

   on:
     pull_request:
     push:
       branches: [main]

   permissions:
     contents: read

   jobs:
     check:
       uses: dizgelabs/dizge-repo-kit/.github/workflows/rust.yml@v0.0.3
   ```

5. Add `/target`, `.task/` and `.env` to `.gitignore`.

## Node.js setup

Add the job to `.github/workflows/ci.yml`:

```yaml
jobs:
  node:
    uses: dizgelabs/dizge-repo-kit/.github/workflows/node.yml@v0.0.3
```

The repository needs:

- pnpm, with its version in `packageManager` of `package.json`, and `pnpm-lock.yaml` in git
- The scripts `lint`, `typecheck`, `build` and `test` in `package.json`; a missing one fails the
  check

| Input | Default | What it is |
|---|---|---|
| `working-directory` | `.` | The folder of `package.json` |
| `node-versions` | `'["24", "26"]'` | The versions the tests run on; the first one also lints and builds |

In the branch rule of `main`, require `node / ok`. It passes when every other job passed, and its
name does not change with the versions.

## Secret scan

Add this job to every repository:

```yaml
jobs:
  secrets:
    uses: dizgelabs/dizge-repo-kit/.github/workflows/secrets.yml@v0.0.3
```

It also finds a secret that a later commit deleted. The log shows where it is, not its value.

## Release

For repositories with crates on crates.io. A push to `main` publishes every crate whose version is new,
adds the git tag, and opens the GitHub release with the text of the changelog. If no version is new, it
does nothing.

1. Publish the first version of each crate by hand, with `cargo publish`. crates.io asks for that.

2. In the settings of the crate on crates.io, add a trusted publisher for GitHub: the owner, the
   repository, and the workflow `release.yml`. Leave the environment empty. No token is stored anywhere.

3. In `.github/workflows/ci.yml`, keep only `pull_request:` under `on:`.

4. Add `.github/workflows/release.yml`:

   ```yaml
   name: release

   on:
     push:
       branches: [main]

   permissions:
     contents: read

   jobs:
     check:
       uses: dizgelabs/dizge-repo-kit/.github/workflows/rust.yml@v0.0.3

     secrets:
       uses: dizgelabs/dizge-repo-kit/.github/workflows/secrets.yml@v0.0.3

     release:
       needs: [check, secrets]
       permissions:
         contents: write
         id-token: write
         pull-requests: read
       uses: dizgelabs/dizge-repo-kit/.github/workflows/release.yml@v0.0.3
   ```

To release, change `version` in `Cargo.toml`, add the entry to `CHANGELOG.md` next to it, and push:

```markdown
## [0.0.2] - 2027-01-05
```

The release stops if the entry is missing. A published version cannot be changed or deleted, so look at
the version before you push.

## Tasks

These are for Rust repositories.


| Task | What it does |
|---|---|
| `check` | Runs `lint` and `test:unit`, before a push |
| `lint` | Checks formatting, clippy, every feature on its own and the documentation |
| `audit` | Looks for known vulnerabilities in the dependencies |
| `fmt` | Applies clippy's fixes and formats the code |
| `test` | Runs every test, the unit tests first |
| `test:unit`, `test:integration`, `test:e2e` | Run one layer |
| `env:init`, `env:check` | Create `.env` from `.env.example`, and compare the two |
| `docker:up`, `docker:down`, `docker:logs`, `docker:ps` | Manage the services in `compose.yml` |
| `tools` | Installs the Cargo tools |

Arguments after `--` go to the command: `task test:unit -- my_test`.

## Tests

Each layer is a folder with a `main.rs`:

```
src/                     unit tests and doc tests
tests/unit/              no outside services
tests/integration/       real services, such as a database
tests/e2e/               the whole system
```

In a workspace, the folders are in `crates/<name>/tests/`. A repository needs at least a library
and `tests/unit`; the other layers are optional.

To require a minimum line coverage from the unit tests, set `COV_MIN` in `Taskfile.yml`:

```yaml
    flatten: true
    vars:
      COV_MIN: 80
```

## Lint rules

The rules are at the top of [`rust.yml`](rust.yml) and apply to every crate; `[lints]` in
`Cargo.toml` cannot turn them off. Mark an exception in the code and give the reason:

```rust
#[expect(clippy::unwrap_used, reason = "the pattern is a constant")]
```

Unsafe code is forbidden, without exceptions.

## Development

This repository uses its own tasks. The tests run them in a copy of `tests/workspace`, and CI runs
`node.yml` on `tests/node`.

```bash
task check
```

## License

[MIT](LICENSE)
