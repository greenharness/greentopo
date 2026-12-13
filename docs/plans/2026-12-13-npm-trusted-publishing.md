---
status: done
branch: prog/follow-ups/t04-npm-trusted-publishing
repos: [greentopo]
adrs: []
ticket: greentopo:follow-ups/t04-npm-trusted-publishing
plan-id: p-01M9QXZ12DQKDWC20HXESG0350
---
# npm trusted publishing

## Review panel

👉 **Decide:** none — approve if dropping `NPM_TOKEN` for OIDC trusted publishing, unverified until t05, is right.
📍 greentopo · 1 phase · next: Phase 1. Panel: backend, platform (sonnet-5-5).
**Changed by review:** verification names the post-t05 OIDC check; t05 dependency stated; pin and rollback noted.
**Verdicts:** round 1 2 approve-with-changes; round 2 platform approve, backend approve-with-changes; 2 carried; words 246 → 362 (×1.47); remove 0, merge 0.

## Picture

```
 tag push -> release.yaml publish-npm
   before: NPM_TOKEN secret -> npm whoami -> npm publish
   after:  OIDC id-token -> npm 11.6.2 -> npm publish --provenance
           npm checks the package's trusted publisher
```

The job keeps its order and provenance; only the credential changes.

## Goal

The `publish-npm` job of the release workflow publishes with the workflow's
OIDC token and no `NPM_TOKEN`, as greengate does. The 4.0.0 publish failed on
an expired token; a token also bypasses the account's 2FA.

## Non-goals

No release (the 4.0.1 release is its own ticket). No change to the npm
settings on npmjs.com (the person's checklist, t05). No change to the
publish order, `--provenance` or the "already published" branch.
Depends on t05: `PUBLISH_NPM` stays unset until each package, platform
packages and root, names this workflow as its trusted publisher.

## Code review

- greentopo: backend, platform (no application code, schema or UI changes: one CI job and its comments)

## Behaviour

- `.github/workflows/release.yaml` job `publish-npm`: no `NODE_AUTH_TOKEN`,
  no `NPM_TOKEN` check, no `npm whoami`, no `registry-url` on `setup-node`.
- It runs `npm install -g npm@11.6.2` (trusted publishing needs npm 11.5.1+).
- A 403 or 404 on publish says the package must name `greenharness/greentopo`
  `release.yaml` as its trusted publisher.
- The `PUBLISH_NPM` comment and the channels summary row name trusted
  publishing, not a token.

## Phases

- [x] Phase 1 — edit the job and verify: `.github/workflows/release.yaml`

## Verification

- `actionlint .github/workflows/release.yaml` reports nothing new (two
  existing SC2035/SC2129 notes on other steps).
- `grep -n 'NPM_TOKEN\|NODE_AUTH_TOKEN\|whoami\|registry-url' .github/workflows/release.yaml`
  finds only the comment lines explaining why `registry-url` is absent.
- Publish order and the explicit package list are unchanged in the diff.
- The `npm@11.6.2` pin equals greengate's `release.yaml`; both
  `package.json.in` templates already carry `repository.url`, which npm
  checks against the OIDC claim.
- Not exercisable before t05: the OIDC publish itself. After t05, a
  `gh workflow run release.yaml --ref <existing tag>` should print npm
  11.6.2 and, per package, "already published" or a provenance publish.
  Until then the OIDC path is unverified.
- Rollback: revert the PR; the old job needs the expired `NPM_TOKEN`, so a
  revert alone does not publish. Published versions are immutable.

## Implementation review

- implementation-review: round 1 approve-with-changes, delta approve-with-changes; plan tick and comments fixed (opus).
- backend: round 1 approve-with-changes (403/404 wording), delta approve; fixed.
- platform: approve; deliberate: Node-floor comment on the npm pin left out, today's Node 22 satisfies it.

Verification: actionlint reports only the two existing notes (lines 238, 283);
the grep for `NPM_TOKEN|NODE_AUTH_TOKEN|whoami|registry-url` hits only the
comment on `registry-url`; publish order and package list are unchanged in
the diff. The OIDC publish itself is unverified until the 4.0.1 release.

## Full reviews (reference)

Carried into implementation: the post-t05 re-run must target an already
fully published tag, never 4.0.0 (a real publish belongs to the release
ticket); an E403 with "cannot publish over" still counts as already published.
Rejected: platform's "repository.url missing" (both templates carry it).

<!-- panel: repos=greentopo adds= reviewers=backend,platform body-sha=f6f5188f321b -->
