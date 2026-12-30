# dizge-repo-kit

Shared tasks and a CI workflow for the Rust repositories of dizge. A repository includes one file
and gets the same commands, lint rules and test layout as the others.

## Setup

1. Install [Task](https://taskfile.dev) 3.54 or later.

2. Add a `Taskfile.yml`:

   ```yaml
   version: '3'

   includes:
     kit:
       taskfile: https://github.com/dizgelabs/dizge-repo-kit.git//rust.yml?ref=v0.0.1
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

   jobs:
     check:
       uses: dizgelabs/dizge-repo-kit/.github/workflows/rust.yml@v0.0.1
   ```

5. Add `/target` and `.task/` to `.gitignore`.

## Tasks

| Task | What it does |
|---|---|
| `check` | Runs `lint` and `test:unit`, before a push |
| `lint` | Checks formatting, clippy and every feature on its own |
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

This repository uses its own tasks. The tests run them in a copy of `tests/workspace`.

```bash
task check
```

## License

[MIT](LICENSE)
