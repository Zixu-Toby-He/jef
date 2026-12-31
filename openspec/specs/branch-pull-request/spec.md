# branch-pull-request Specification

## Purpose
Opening a GitHub pull request or GitLab merge request from a branch into a base branch in every repository (`jef pr <branch> [base]`, alias `jef mr`), with the host tools `gh` and `glab`.

## Requirements

### Requirement: Open requests in every repository
`jef pr <branch> [base]` (alias `jef mr`) SHALL open a request from `<branch>` into the base in every repository where it can, using `gh pr create` for GitHub and `glab mr create` for GitLab, and print the new request's URL under that repository's header. Both names SHALL be validated as branch names (exit 2 when invalid). The base SHALL be found as in `jef compare`.

#### Scenario: Two hosts
- **WHEN** `api` is on GitHub and `web` on a GitLab named in `[forges]`, both have `feature` on origin, and the user confirms `jef pr feature main`
- **THEN** a pull request is created for `api` with `gh`, a merge request for `web` with `glab`, and both URLs are printed

### Requirement: Repositories that are skipped
A repository SHALL be skipped with the reason when its origin host is Bitbucket or unknown (the compare URL is shown when there is one), when `<branch>` is the base, when origin lacks the base, when `<branch>` exists neither locally nor on origin, or when an open request from `<branch>` into the base already exists (its URL is shown).

#### Scenario: Existing request
- **WHEN** `api` already has an open pull request from `feature` into `main`
- **THEN** `api` is skipped with that pull request's URL and no new one is created

### Requirement: Tool check
Before asking anything, `jef pr` SHALL check that each tool the selected repositories need is installed and logged in for each host (`gh auth status --hostname <host>`, `glab auth status --hostname <host>`). When one is missing or not logged in it SHALL stop with exit 1, print the install command for the platform or the login command, and change nothing. It SHALL never install a tool.

#### Scenario: glab missing
- **WHEN** a selected repository is on GitLab and `glab` is not installed
- **THEN** jef prints how to install `glab` and exits 1 before any question

### Requirement: Push a branch only local
When `<branch>` exists locally but not on origin in some repositories, `jef pr` SHALL ask once whether to push it there, and on yes run `git push -u origin <branch>` in those repositories before creating requests. `--push` SHALL answer yes. With `--yes` and without `--push`, those repositories SHALL be skipped. A failed push SHALL count that repository as failed.

#### Scenario: Declined push
- **WHEN** `feature` is only local in `web` and the user answers no to the push question
- **THEN** `web` is skipped as not on origin and the other repositories get requests

### Requirement: Request details asked once
`jef pr` SHALL ask once for all repositories: title (default: the subject of `<branch>`'s latest commit in the first repository), description (optional), reviewers (comma-separated), assignee (default: the logged-in user), draft (default no) and labels. Each question SHALL have a flag that answers it. With `--yes`, unanswered questions take their defaults. Without a terminal and without `--yes`, jef SHALL stop with exit 2.

#### Scenario: Assignee default
- **WHEN** the user presses Enter at the assignee question
- **THEN** each request is assigned to the user logged in to that host's tool

### Requirement: Merge options per host
For GitLab, `jef pr` SHALL ask whether to squash commits and whether to delete the source branch on merge (both default yes) and pass them to `glab mr create`. For GitHub, it SHALL ask whether to turn on auto-merge with squash and branch deletion, saying it merges by itself once requirements pass (default no). On yes it SHALL run `gh pr merge --auto --squash --delete-branch` after creating; if that fails the request still counts as created, with a warning.

#### Scenario: GitHub auto-merge not allowed
- **WHEN** the user turns on auto-merge and a repository does not allow it
- **THEN** that pull request is created, a warning is shown for that repository, and it counts as done

### Requirement: Confirmation, dry run and result
After the questions, `jef pr` SHALL list per repository what it will do and ask for confirmation (`--yes` skips it). With `-n`/`--dry-run` it SHALL show that plan and the commands it would run, then stop without pushing or creating anything. While creating it SHALL show the progress line labelled `requests created`, and end with `Summary: N created, F failed, S skipped` (exit 3 when any failed).

#### Scenario: Dry run
- **WHEN** the user runs `jef pr feature -n --title "Add login"`
- **THEN** the `gh`/`glab` commands are printed and nothing is pushed or created

### Requirement: Running the tools
`gh` and `glab` SHALL be run with arguments only, never through a shell, with their prompts turned off and the repository named explicitly. `JEF_GH` and `JEF_GLAB` SHALL name programs to run instead. `--open` SHALL open each new request's URL in the browser as `jef compare` does.

#### Scenario: Title with shell characters
- **WHEN** the title is `Fix $HOME; rm -rf /`
- **THEN** it reaches `gh` or `glab` as one argument, unchanged
