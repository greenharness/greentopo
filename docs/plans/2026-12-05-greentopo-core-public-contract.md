---
status: active
plan-id: p-01M93Y612A9SFV5A49KFFQNXGR
canonical: decisions:docs/plans/2026-12-05-greencrag-build-plan.md
phases: [P1]
branch: feat/core-public-contract
repos: [greentopo]
adrs: [ADR-0093]
---
# greentopo-core public contract (slice P1 of the greencrag build plan)

Pointer plan. The canonical plan is `decisions/docs/plans/2026-12-05-greencrag-build-plan.md`;
this repository carries its phase P1: make `parse::unknown_fields` `pub`, name the items
greencrag builds on as the library's public contract (SEMANTICS section 15.2), and add a
conformance test that uses them from outside the crate.

## Code review
- greentopo: backend, lang:rust
