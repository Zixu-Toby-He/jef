## Why

After `jef merged -D -y` deleted 77 branches, the summary said `0 done`: it counts repositories, and every repository with even one branch that couldn't be deleted counts as failed. During the deletion nothing shows progress, because it runs after the parallel runner, and the same is true of `jef compare` opening tabs.

## What Changes

- `jef merged -D` (and its dry run) ends with a summary in branches: `Summary: 77 deleted, 2 could not be deleted, 3 kept` (dry run: `Summary: 77 to delete, 3 kept`), plus `, 1 repository could not be fetched` when a fetch failed. The exit status is 3 when a branch could not be deleted or a fetch failed. The plain listing keeps the repository summary.
- The progress line can count items other than repositories, labelled with what it counts. While `jef merged -D` deletes, it shows `⠹ [██████░░░░░░░░░░░░░░] 23/77 branches deleted alpha`: the bar fills as branches are handled and the counter says how many were deleted. `jef compare` shows `2/9 tabs opened` while opening tabs.

## Impact

- Specs: `branch-merged`, `target-discovery`, `branch-compare`.
- Files: `src/ui/progress.rs`, `src/commands/merged.rs`, `src/commands/compare.rs`, `tests/merged.rs`, README, CHANGELOG.
