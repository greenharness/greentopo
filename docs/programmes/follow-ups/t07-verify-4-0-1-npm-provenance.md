+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greentopo"]
+++
# Verify greentopo 4.0.1 on npm for the four platform packages not yet checked

## Question

t06 closed with its Resolution saying all seven npm packages carry 4.0.1
"with provenance". Its closing session checked only three: the root
`@greenharness/greentopo`, `-darwin-arm64` and `-win32-x64` (attestations
present). It did not check attestations on the other four platform
packages, did not run `npx @greenharness/greentopo --version`, and the
pre-push `greenspotter-cli-probe` gate was deferred to CI on both pushes
of the release (host busy). Close those gaps, or record which one is
still unverified.

## Look at

- `npm view @greenharness/greentopo-<platform> version` and
  `npm audit signatures` (or the registry attestation endpoint) for each
  platform package not named above.
- `npx --yes @greenharness/greentopo@4.0.1 --version` on a machine with
  the platform package it resolves.
- The release run 49140400574 and the PR #84 check list: whether the
  `greenspotter-cli-probe` gate ran in CI for tag `v4.0.1` (sha 47a450e).
  If it did not run, run it locally on 47a450e.

## Answer looks like

- Each of the seven packages reads 4.0.1 on npm, and each has a
  provenance attestation; the list of packages checked is in the Resolution.
- `npx … --version` prints 4.0.1.
- The `greenspotter-cli-probe` outcome for 47a450e is recorded in the
  Resolution: passed in CI, or passed locally, or failed (then file a
  follow-up ticket for the failure).
- Any package that fails a check is named, with the registry output, and
  filed as a follow-up in this map rather than fixed here.
