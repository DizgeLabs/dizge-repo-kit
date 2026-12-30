# AGENTS.md

Shared CI workflows for the repositories of dizge, and shared tasks for the Rust ones. The other
repositories call them by tag.

## Layout

- `rust.yml`: the tasks
- `.github/workflows/rust.yml`: the CI workflow for Rust; it only calls the tasks
- `.github/workflows/node.yml`: the CI workflow for Node.js; it calls the scripts in `package.json`
- `.github/workflows/secrets.yml`: looks for secrets in every commit
- `.github/workflows/release.yml`: publishes the crates of a repository on crates.io
- `.github/workflows/ci.yml`: this repository's own CI; it runs the workflows above, but not `release.yml`
- `tests/node/`: the small project `node.yml` is tried on
- `tests/unit/`: runs the tasks in a copy of `tests/workspace/`
- `tests/integration/`: the same for the tasks that need the network
- `src/lib.rs`: the helper for those tests

## Commands

- `task check`: lint and tests, before every commit
- `task test:unit -- <name>`: one test

## Rules

- Keep it simple: plain commands in `rust.yml`, no helper scripts, no shared code between similar
  tasks.
- Test every change in behavior by running the task.
- Update `README.md` when a task or a variable changes.
- A change that another repository notices gets a line in `CHANGELOG.md`, in the same commit. It says what
  is different for them.
- Renaming or removing a task or a variable breaks other repositories. Ask first.
- Never print a value from `.env`.
- Never move a published tag. Release a new one.
- Start commit messages with `feat:`, `fix:` or `docs:`, and end them with `Assisted By Dizge`.
