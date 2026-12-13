+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: all seven 4.0.1 npm packages carry provenance, npx prints 4.0.1, and cli-probe passes on 47a450e.

Checked 2026-12-13 with `npm view <pkg>@4.0.1 version dist.attestations.provenance.predicateType`:
each reads `4.0.1` with predicateType `https://slsa.dev/provenance/v1` and an attestation URL
on registry.npmjs.org. Packages (seven): `@greenharness/greentopo`, `-darwin-arm64`,
`-darwin-x64`, `-win32-x64`, `-linux-x64-gnu`, `-linux-x64-musl`, `-linux-arm64-gnu`
(the root's optionalDependencies list exactly these six platform packages; the
`-linux-x64`, `-linux-arm64` and `-win32-arm64` names do not exist and are not published).
Signatures were not re-verified cryptographically (`npm audit signatures`); only the
attestation's presence and type were read.

`npx --yes @greenharness/greentopo@4.0.1 --version` on this machine (darwin-arm64, so it resolved `@greenharness/greentopo-darwin-arm64`) printed `greentopo 4.0.1`; the other platforms were not run.

`greenspotter-cli-probe` is a pre-push gate (greengate.conf), not a CI job: run 49140400574
(success, sha 47a450e) and the PR #84 checks have no such job. Run locally on 47a450e
(`greenspotter cli-probe`): all five probes PASS (`-h`, `--help`, `--bogus --help` exit 0;
`--version` exit 0; `--bogus-flag-for-probe` exit 2).

No package failed a check; no follow-up filed.
