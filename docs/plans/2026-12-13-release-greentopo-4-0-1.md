---
status: active
branch: prog/follow-ups/t06-release-greentopo-4-0-1
repos: [greentopo]
adrs: []
ticket: greentopo:follow-ups/t06-release-greentopo-4-0-1
plan-id: p-01M9R4VR04Q8QKJ5ZGV4X4ZQ2D
---
# Release greentopo 4.0.1

## Review panel

👉 **Decide:** none — approve if cutting 4.0.1 now that OIDC publishing is set is right.
📍 greentopo · 2 phases · 2 releases · next: Phase 1. Panel: backend, lang:rust, tui, unix (sonnet-5-5).
**Changed by review:** PUBLISH_NPM and merge-commit checks before the tag; failure rule; attestation and npx checks.
**Verdicts:** round 1 4 approve-with-changes; round 2 2 approve; 2 carried; words 271 → 412 (×1.52); remove 0, merge 0.
📄 Full reviews: [2026-12-13-release-greentopo-4-0-1.reviews.md](2026-12-13-release-greentopo-4-0-1.reviews.md)

## Picture

```
main (OIDC publish) -> bump PR
   -> merge -> tag v4.0.1
   -> release.yaml -> npm 4.0.1
```

The bump PR lands first, then the tag ships main to npm; the same tag
also publishes 4.0.1 to GitHub, crates.io and the tap.

## Goal

Ship greentopo 4.0.1 so npm carries the 4.x line. v4.0.0 is on GitHub,
crates.io and the Homebrew tap, but its npm publish failed on an expired
token (run 49080896416). The person chose to leave 4.0.0 off npm and cut
4.0.1 from main, whose `publish-npm` job now uses OIDC trusted publishing
(PR #83) with each package's trusted publisher set (t05).

## Non-goals

- No code change; no rerun of the v4.0.0 release.
- Deleting the `NPM_TOKEN` secret is the person's step.

## Code review

- greentopo: none — version strings and release notes only

## Behaviour

- `Cargo.toml` (`[workspace.package] version` and the `greentopo-core`
  dependency) and `Cargo.lock` read `4.0.1`.
- `CHANGELOG.md` gets `## v4.0.1` below `## Unreleased`, saying 4.0.0 was
  not published to npm and that 4.0.1 publishes by trusted publishing.
- After the merge, tag `v4.0.1` on the merge commit with
  `amont land --tag v4.0.1`; the release workflow publishes everything.

## Phases

- [x] Phase 1 — version bump and notes: `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`.
- [ ] Phase 2 — after the merge: tag the commit whose `Cargo.toml` reads 4.0.1, watch the run, verify npm, then close the ticket with its Resolution in a second PR.

## Verification

- Phase 1: `grep -m1 '^version = ' Cargo.toml` → 4.0.1; `cargo metadata
  --locked --offline` exits 0; `greentopo` and `greentopo-core` in
  `Cargo.lock` and the path dependency read 4.0.1; `grep -c '^## v4.0.1'
  CHANGELOG.md` → 1 and its body names npm and trusted publishing.
- Phase 2, before the tag: `git rev-parse origin/main` is the merge commit
  and its `Cargo.toml` reads 4.0.1; `gh variable get PUBLISH_NPM -R
  greenharness/greentopo` → `true` (unset, the npm job skips and the run
  is still green).
- Phase 2, after: read the run's `conclusion` and every job's
  (`gh run view <id> --json conclusion,jobs`); "publish to npm" is
  `success`, not `skipped`. `npm view <pkg>@4.0.1 dist.attestations` is
  non-empty for the root and each of the six platform packages (names in
  `scripts/npm-pack.sh`); `npx @greenharness/greentopo@4.0.1 --version`
  runs.
- Failure: never move or delete the tag. A failed job is re-run with
  `gh run rerun <id> --failed`; an npm 403/404 means a package's trusted
  publisher is wrong, fixed then re-run the same way. A package published
  half-way that cannot be re-run is superseded by 4.0.2.

## Implementation review

- implementation-review (opus): approve-with-changes (33k, 26 s): Resolution moved to Phase 2, observed results recorded; `git diff v4.0.0 origin/main -- crates Cargo.toml` empty.

## Observed (Phase 1)

- `grep -m1 '^version = ' Cargo.toml` → `version = "4.0.1"`; `cargo metadata --locked --offline` → exit 0; `grep -c '^## v4.0.1' CHANGELOG.md` → 1; no change under `crates/` since v4.0.0. Pre-commit clippy and cargo-test passed.

<!-- panel: repos=greentopo reviewers=backend,lang:rust,tui,unix body-sha=ff42c171fe6f -->
