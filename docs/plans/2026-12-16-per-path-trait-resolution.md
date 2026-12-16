---
status: active
branch: prog/follow-ups/f252-greentopo-no-per-path-trait-resolution
repos: [greentopo]
adrs: []
ticket: decisions:follow-ups/f252-greentopo-no-per-path-trait-resolution
---
# Resolve the traits and rules of one path

## Goal

`areas:` and `disclaims:` lines act per path, but no command shows it.
`rules` parses `--path` and ignores it, and `traits` reports only the
repository's union. Make the effect of a line on one path visible.

## Non-goals

- `disclaims:` stays display-only (SEMANTICS 2.5): it never subtracts a trait.
- No change to `relevant`, `check` or any verdict.

## Code review

- greentopo: lang:rust, unix

## Behaviour

- `greentopo traits --path <p>` (repeatable) prints, per path, the traits its
  matching areas give (`uncovered: every rule applies` when none match) and the
  `disclaims` globs that also match it. `--json` carries the same.
- `greentopo rules --path <p>` filters through `Scope::for_query` with those
  paths, as `relevant` does; the omitted notice counts what was hidden.
  The MCP `greentopo_rules` tool is unchanged.

## Phases

- [x] Phase 1 — `Filter.paths`, `rules --path`, `traits --path`, tests, docs.

## Verification

- Tests: an `areas:` path resolves its trait's rules; a path under a
  `"**": []` area resolves none of them; a `disclaims:` path is reported with
  its glob and keeps the traits its areas give (disclaims never subtract); an uncovered path is unfiltered.
- `rules --path` with `--all-repos` or `--all-traits` is refused (exit 2).
- Run: `cargo test -p greentopo --test traits` → 28 passed; clippy and fmt
  run by the commit gate (26 checks passed).
- `cargo test --workspace`, `cargo clippy`, `cargo fmt --check`.
