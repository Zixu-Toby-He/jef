## 1. Shared code

- [x] 1.1 Move the base and remote-branch lookup out of `src/commands/compare.rs` into a shared helper that `compare` and `pr` both use; `compare` behaviour stays the same
- [x] 1.2 `src/ui/ask.rs`: a text question with a default (`ask`, `ask_yes_no`) and a testable `*_with` form, suspending the progress line like `confirm`
- [x] 1.3 `src/forge_cli.rs`: tool per host kind, `JEF_GH`/`JEF_GLAB`, the installed and logged-in checks, install and login hints per platform, and pure argv builders for list, create and auto-merge, with unit tests

## 2. Command

- [x] 2.1 `src/cli.rs`: `Pr(PrArgs)` with alias `mr`; `branch`, `base`, `--title`, `--body`, `--reviewer`, `--assignee`, `--draft`, `--label`, `--squash`, `--delete-branch`, `--auto-merge`, `--push`, `--open`, `-y`, `-n`
- [x] 2.2 `src/commands/pr.rs`: plan in parallel, tool check, push question, details, confirmation, push, create with progress, auto-merge, summary
- [x] 2.3 Dispatch in `src/commands/mod.rs`

## 3. Tests

- [x] 3.1 `tests/pr.rs` with fake `gh` and `glab` that record their argv: created, skipped (Bitbucket, unknown, existing, no branch), missing tool, not logged in, push accepted and declined, assignee default, GitLab squash/delete, GitHub auto-merge and its failure, dry run, a failed create (exit 3), and `-j 1` equal to `-j 4`
- [x] 3.2 Unit tests for argv building, hints and the ask helpers

## 4. Docs

- [x] 4.1 README section and command table row, CHANGELOG under Unreleased, `skills/jef/SKILL.md` (agents run it only when asked, with flags and `-y`), `docs/site/index.html`
