---
status: active
branch: prog/follow-ups/t03-release-greentopo-4-0-0
repos: [greentopo]
adrs: []
ticket: greentopo:follow-ups/t03-release-greentopo-4-0-0
plan-id: p-01M9PT2YPVHSGAXJ118ETYCTHP
---
# Release greentopo 4.0.0

## Review panel

👉 **Decide:** none — approve if releasing 4.0.0 now that relais v0.111.0 reads stderr is right.
📍 greentopo · 2 phases · 2 releases · next: Phase 1. Panel: backend, lang:rust, platform, tui, unix (sonnet-5-5), codex.
**Changed by review:** dispatch dry run and merge-commit check before the tag; rerun failed jobs, never re-dispatch; migration scoped to exit 1–3.
**Verdicts:** round 1 5 approve-with-changes; round 2 2 approve, 3 approve-with-changes; codex approve-with-changes; 12 carried; words 398 → 548 (×1.38); remove 0, merge 0.
📄 Full reviews: [2026-12-13-release-greentopo-4-0-0.reviews.md](2026-12-13-release-greentopo-4-0-0.reviews.md)

## Picture

```
 relais v0.111.0 released          greentopo main (PR #76, breaking)
 reads the --json error            error document on stderr
 document from stderr                         |
          |                                   v
          +------> gate lifted ----> bump PR: Cargo.toml 4.0.0,
                                     CHANGELOG ## v4.0.0, ticket closed
                                              |
                                              v  merge
                                     tag v4.0.0 -> release.yaml
                                     -> binaries, npm, crates, tap
```

The relais release lifts the hold; the bump PR, then the tag, ship what
main already carries.

## Goal

Ship the breaking change of PR #76 (under `--json`, the error document of
exit 1, 2 or 3 goes to stderr) as greentopo 4.0.0. The release was held
until a relais release read the document from stderr: relais v0.111.0
(tag on `bf1cde3`, release workflow green) does, so 4.0.0 can go out.

## Non-goals

- No code change: main already carries the behaviour since PR #76.
- No 3.x release from main.
- Installing relais v0.111.0 on this machine is not this ticket's work.

## Code review

- greentopo: none — version strings and release notes only (backend, lang:rust, platform, unix, tui left out: no code, CLI output or workflow changes)

## Behaviour

- `Cargo.toml` `[workspace.package] version` and the `greentopo-core`
  dependency read `4.0.0`; `Cargo.lock` follows.
- `CHANGELOG.md` gets a `## v4.0.0` heading directly below
  `## Unreleased`, as v3.1.0 did, over the Breaking note. The note says
  "This is 4.0.0", names relais v0.111.0 as the release that reads stderr
  (then stdout), and keeps the exit status as the contract: the stderr
  document exists only on exit 1, 2 or 3 (a usage error may be plain
  text), while verdicts (exit 4–7) and reports stay on stdout. Its
  migration branches on that status before reading `2>err.json`.
- After the merge, tag `v4.0.0` on the merge commit; the release workflow
  publishes the binaries, the npm packages, the crates and the tap formula.

## Phases

- [x] Phase 1 — version bump and notes: `Cargo.toml`, `Cargo.lock`,
  `CHANGELOG.md`, and the ticket's Resolution in
  `docs/programmes/follow-ups/t03-release-greentopo-4-0-0.md`.
- [ ] Phase 2 — after the merge: check `git ls-remote --tags origin v4.0.0`
  is empty and `origin/main` is the bump PR's merge commit; run the
  `release.yaml` `workflow_dispatch` dry run with tag `v4.0.0` and require
  success; tag that commit (`amont land --tag v4.0.0`), watch the run. A
  failed publish job is re-run in its own run (`gh run rerun --failed`),
  since a fresh dispatch rebuilds and clobbers assets the tap already
  hashed; the tag is never moved, and a bad publish is superseded by 4.0.1.

## Decision log

- 2026-12-13 — the bump PR lands before the tag, as for v3.1.0 (PR #75),
  because the release guard compares the tag with `Cargo.toml` and the
  `CHANGELOG.md` heading.

## Verification

- Phase 1: `target/debug/greentopo --version` (an unlocked build) →
  `greentopo 4.0.0`; `cargo metadata --locked --offline` → exit 0;
  `git diff --exit-code Cargo.lock` → clean. `cargo build --locked` did not
  run: no host slot within 300 s.
- Phase 1: a broken corpus (`.adr.yaml` = `nonsense: [`),
  `resolve release.trigger --json >out 2>err` → exit 3, `out` 0 bytes,
  `jq -e '.ok==false' err` → true. `resolve --bogus --json` → exit 2, `out`
  empty, plain-text stderr. `resolve no.such.key --json` → exit 7, stderr
  empty, document on stdout.
- Phase 1: the CHANGELOG snippet, run as written on exit 0, 7, 3 and a
  usage error → the verdict, the verdict, the error document, the usage
  text.
- Phase 1: `grep -m1 '^version = ' Cargo.toml` → `version = "4.0.0"`;
  `grep -c '^## v4.0.0' CHANGELOG.md` → 1.
- Phase 1: pre-commit clippy and cargo-test were deferred to CI (host busy,
  60 min queue); the PR checks run them before the merge.
- Phase 2: every job of the release run concluded success (or skipped as
  unarmed, as for v3.1.0); `gh release view v4.0.0` lists the binaries;
  npm, crates.io and the tap formula read 4.0.0 where their job ran →
  <result>.

## Implementation review

- implementation-review (opus): approve-with-changes, round 1 (37k, 36 s): a Resolution claiming the tag fixed in 0e40937; plan rows filled here.
- Delta (opus): approve-with-changes (20k, 21 s): round 1 resolved; `status = "closed"` deliberate: the ticket protocol closes it in the PR.

## Outcome

Phase 1 is in the PR. Next: Phase 2, the tag and the release, after the
merge; its evidence is the release run and the PR comment, not this file.

<!-- panel: repos=greentopo reviewers=backend,lang:rust,platform,tui,unix,codex body-sha=a7a90d490b8e -->
