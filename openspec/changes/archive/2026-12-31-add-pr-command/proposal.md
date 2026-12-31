## Why

Shipping a feature that spans several services means opening a pull or merge request in each repository by hand, filling in the same title, reviewers and options every time.

## What Changes

- New command `jef pr <branch> [base]` (alias `jef mr`): open a GitHub pull request (with `gh`) or a GitLab merge request (with `glab`) from `<branch>` into the base in every repository, after asking once for the title, description, reviewers, assignee (yourself by default), draft, labels and merge options.
- The base is found as in `jef compare`; the host kind comes from the origin URL and `[forges]`.
- Before any question, jef checks that the needed tools are installed and logged in for each host, and prints how to install or log in when they are not. It never installs anything.
- Where `<branch>` exists locally but not on origin, jef offers to push it (`--push` answers yes).
- On GitLab, squash and delete-source-branch are set on the merge request; on GitHub they turn on auto-merge (`gh pr merge --auto --squash --delete-branch`), which defaults to no because it merges by itself.
- Repositories that already have an open request from `<branch>` to the base are skipped with its URL. `-n` shows the plan and the exact commands without changing anything.
- `JEF_GH` and `JEF_GLAB` name the programs to run instead of `gh` and `glab` (used by the tests).

## Impact

- Specs: new `branch-pull-request`.
- Files: `src/cli.rs`, `src/commands/pr.rs`, `src/commands/mod.rs`, `src/forge_cli.rs`, `src/ui/ask.rs`, shared base lookup moved out of `src/commands/compare.rs`, `tests/pr.rs`, README, CHANGELOG, `skills/jef/SKILL.md`, `docs/site/index.html`.
