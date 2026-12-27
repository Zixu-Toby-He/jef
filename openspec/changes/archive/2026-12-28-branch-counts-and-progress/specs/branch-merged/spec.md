## MODIFIED Requirements

### Requirement: Dry run
With `-D`, `-n`/`--dry-run` SHALL print "Would delete these merged branches:" followed by the same bulleted blocks as the listing (indented by 2, problems under the repository name, checked-out branches marked `(checked out, kept)`), never prompt (even with `-y`) and change nothing. It SHALL NOT print per-branch "Would delete" lines or "Working directory" headers. It SHALL end with the summary in branches (see "Summary in branches").

#### Scenario: Dry run with yes
- **WHEN** the user runs `jef merged -D -n -y` and `alpha` has merged branch `feat` locally and on origin
- **THEN** the output has `Would delete these merged branches:`, `  Total: 2 branches in 1 repository`, `  alpha (2)`, `    local (1)`, `      - feat`, `    remote (1)`, `      - origin/feat`, no question is asked and no branch is removed

### Requirement: Deletion result list
After deleting, `jef merged -D` SHALL print "Deleted merged branches:" followed by the plan's blocks: deleted branches plainly, the checked-out branch marked `(checked out, kept)` and branches that could not be deleted marked `(could not delete)`, with git's error output indented below. It SHALL NOT print per-branch "Deleted ..." lines.

#### Scenario: Deleted list
- **WHEN** the user runs `jef merged -D -y`, `alpha` has merged branch `feat` locally and on origin and `beta` has merged origin branch `other`
- **THEN** after "Deleted merged branches:" the output shows `  Total: 3 branches in 2 repositories`, `  alpha (2)`, `    local (1)`, `      - feat`, `    remote (1)`, `      - origin/feat`, then `  beta (1)`, `    remote (1)`, `      - origin/other`

#### Scenario: Remote refuses
- **WHEN** origin rejects the deletion in `alpha`
- **THEN** `      - origin/feat (could not delete)` is shown and the exit status is 3

#### Scenario: One branch refused
- **WHEN** origin refuses to delete `origin/locked` (rejecting any push that includes it) and `origin/one` and `origin/two` are also merged
- **THEN** `origin/one` and `origin/two` are deleted, `      - origin/locked (could not delete)` is shown with the server's message below it, the counts say 2 branches and the exit status is 3

## ADDED Requirements

### Requirement: Summary in branches
With `--delete`, the summary SHALL count branches, not repositories: after deleting `Summary: N deleted, F could not be deleted, K kept`, in the dry run `Summary: N to delete, K kept`, where kept counts kept and changed branches. When fetches failed, `, R repositories could not be fetched` SHALL follow. The exit status SHALL be 3 when a branch could not be deleted or a fetch failed, else 0. The listing keeps the repository summary.

#### Scenario: Some branches refused
- **WHEN** 77 merged branches are deleted, origin refuses 2 and 3 are checked out
- **THEN** the output ends with `Summary: 77 deleted, 2 could not be deleted, 3 kept` and the exit status is 3

#### Scenario: Dry run summary
- **WHEN** the user runs `jef merged -D -n` with 4 deletable branches and 1 kept
- **THEN** the output ends with `Summary: 4 to delete, 1 kept` and the exit status is 0

### Requirement: Deletion progress
While deleting, `jef merged -D` SHALL show the progress line for branches (see target-discovery "Progress line for other items"), labelled `branches deleted`: the bar fills as branches are handled and the counter shows how many were deleted.

#### Scenario: Progress while deleting
- **WHEN** `jef merged -D -y` runs on a terminal and has deleted 23 of 77 branches
- **THEN** stderr shows `23/77 branches deleted` with the repository being worked on, and the line is gone before "Deleted merged branches:" is printed
