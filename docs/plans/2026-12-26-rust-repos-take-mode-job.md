---
canonical: decisions:docs/plans/2026-12-26-rust-repos-take-mode-job.md
phases: [2]
ticket: decisions:rnd-ci-rollout/t03-migrate-rust-github
canonical-plan-id: p-01MAQVYP50MFZB444WCP9MMQDE
status: done
---
# The Rust repositories take the mode job (greentopo)

Part of [The Rust repositories take the mode job](https://github.com/fredericrous/decisions/blob/main/docs/plans/2026-12-26-rust-repos-take-mode-job.md).

## Code review

- greentopo: platform (the rest left out: one workflow file, no Python)

The branch also refreshes the vendored decisions pack and the generated
`AGENTS.md` block, both behind when it started: a refresh rides the change at
hand, never a sweep of its own.

## Implementation review

- implementation-review: approve-with-changes; both findings fixed in the plans: the `actionlint` row, and the line above on the pack. 107k tokens, 60 s.
- platform: approve-with-changes; its one finding (a single artifact extracts flat) is refuted by the pinned action's source, recorded in the canonical plan's Outcome. 73k tokens, 74 s.

## Outcome

- #92 merged as `631bed3` on `greensummit/push-gate` `success`, with `deps`, `rust`, `msrv` and `main-tests` skipped on the pull request.
- Main's run 51902158339 passed every job and posted `greensummit/main-tests` `success`, `main green`.
