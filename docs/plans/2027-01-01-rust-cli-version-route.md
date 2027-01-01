---
canonical: decisions:docs/plans/2027-01-01-rust-cli-version-route.md
phases: [3, 4]
ticket: decisions:follow-ups/f542-rust-cli-family-version-route
canonical-plan-id: p-01MB80X49E6QJGQ1X0TWT43ZBZ
status: active
---
Part of [Rust CLI version route](https://github.com/fredericrous/decisions/blob/main/docs/plans/2027-01-01-rust-cli-version-route.md).

## Code review

- greentopo: platform, lang:rust (backend, unix, tui left out: CI YAML, a signer line, a spec file, one Cargo requirement operator, tests regrouped into `own_version` modules and a version bump)

## Implementation review
- implementation-review (opus): approve after one delta. Fixed: four more version tests out of the gate, count check, observed runs.
- platform, lang:rust (sonnet): approve after one delta. Deliberate: the signing key is a plain repository secret, as grh's.
