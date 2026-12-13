# Release greentopo 4.0.0: full reviews

All seats ran on sonnet; Codex ran at high effort.

## Round 1 (body 4d2244650e95)

- backend: approve-with-changes (17k, 19 s). 1 medium verify crates and tap, recovery path (accepted); 2 low expected outputs (rejected: rewritten rows carry them); 3 low Unreleased contents (rejected: only the Breaking note); 4 low tag absent and merge-commit check (accepted).
- lang:rust: approve-with-changes (17k, 18 s). 1 low `cargo build --locked` (accepted); 2 low name four 3.1.0 sites (rejected: --locked build and guard grep catch it); 3 low heading placement (accepted).
- platform: approve-with-changes (17k, 17 s). 1 high dispatch dry run before the tag (accepted); 2 medium confirm merge commit (accepted); 3 medium every job verified (accepted); 4 medium resume path (accepted, later corrected by Codex); 5 low blast radius (rejected: the Breaking note covers every consumer).
- tui: approve-with-changes (14k, 12 s). 1 medium runnable migration (accepted); 2 low "This is 4.0.0" (accepted); 3 low literal outputs (rejected: PR body carries them).
- unix: approve-with-changes (14k, 14 s). 1 medium stream check (accepted); 2 medium relais and pipe idiom (accepted); 3 low tag safety (accepted).

## Round 2 (body 4805e3756509), all carried into implementation

- backend: approve-with-changes (20k, 18 s). low: name `--ref main`; low: name the failing command; low: picture lacks dry run.
- lang:rust: approve (14k, 8 s).
- platform: approve-with-changes (15k, 10 s). medium: list skip-allowed jobs and their gating variable; low: confirm the guard ran in the dry run.
- tui: approve-with-changes (15k, 9 s). low: pipe form failure-only; low: read err.json only on non-zero.
- unix: approve (15k, 8 s). low: one failing command per exit code.

## Codex (body 4805e3756509)

approve-with-changes. 1 high: non-zero status does not identify a stderr document (verdicts 4–7 and reports on stdout, usage errors plain text) — accepted. 2 high: a fresh dispatch rebuilds and clobbers assets the tap hashed; rerun the failed jobs — accepted. 3 medium: close the ticket only after Phase 2 — rejected: the programme protocol closes it in the PR's closing commit.

## Delta after Codex (body a7a90d490b8e), all carried into implementation

- backend: approve-with-changes (16k, 12 s). medium: the stream check must pick an exit-1 command; a usage error is checked for status and empty stdout only.
- lang:rust: approve (13k, 6 s).
- platform: approve (14k, 13 s). low: workflow comments at release.yaml:327/482/566 still describe dispatch resume; low: rerun valid only while artifacts are retained.
- tui: approve-with-changes (16k, 17 s). medium: exact migration snippet in the CHANGELOG; low: plain-text fallback; low: name the command.
- unix: approve-with-changes (14k, 12 s). low: exit 1 or 3 command, a verdict run, record the usage error's form.
