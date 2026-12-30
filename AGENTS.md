# AGENTS.md

Shared tasks and a CI workflow for the Rust repositories of dizge. The other repositories include
them by tag, so a change here reaches all of them.

## Layout

- `rust.yml`: the tasks
- `.github/workflows/rust.yml`: the CI workflow; it only calls the tasks
- `tests/unit/`: runs the tasks in a copy of `tests/workspace/`
- `src/lib.rs`: the helper for those tests

## Commands

- `task check`: lint and tests, before every commit
- `task test:unit -- <name>`: one test

## Rules

- Keep it simple: plain commands in `rust.yml`, no helper scripts, no shared code between similar
  tasks.
- Test every change in behavior by running the task.
- Update `README.md` when a task or a variable changes.
- Renaming or removing a task or a variable breaks other repositories. Ask first.
- Never print a value from `.env`.
- Never move a published tag. Release a new one.
- Start commit messages with `feat:`, `fix:` or `docs:`, and end them with `Assisted By Dizge`.
