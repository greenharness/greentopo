---
status: done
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

## Verification
- `cargo test -p greentopo-core --test public_contract`: input = each section 15.2 item used from outside the crate; expected = 6 tests pass; actual = 6 passed.
- `cargo test -p greentopo-core`: whole crate passes after the change; actual = ok.

## Implementation review
- implementation-review: approve-with-changes; fixed: public `unknown_fields` returns `Vec<Finding>` (the pushing form stays private as `push_unknown_fields`), test names, non-map case, CRLF, check id and hint asserted, Verification added.
- code-review backend, lang:rust: approve-with-changes; fixed with the same edits.

## Decision log
- The plan said "make `unknown_fields` `pub`"; review found an out-parameter in a public contract is a major-version trap, so the public item returns `Vec<Finding>`.
