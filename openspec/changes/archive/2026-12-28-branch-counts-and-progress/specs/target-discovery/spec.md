## ADDED Requirements

### Requirement: Progress line for other items
When a command works through items other than repositories after its scan (branches to delete, tabs to open), the same progress line SHALL count those items: the bar fills as items are handled, "N/M" is followed by a label saying what N counts (such as `branches deleted`), then the repository being worked on. The same terminal and `--no-progress` rules apply.

#### Scenario: Counting deleted branches
- **WHEN** `jef merged -D -y` has handled 23 of 77 branches on a terminal, deleted all of them and is working in `alpha`
- **THEN** stderr shows a line like `⠹ [█████░░░░░░░░░░░░░░░] 23/77 branches deleted alpha`
