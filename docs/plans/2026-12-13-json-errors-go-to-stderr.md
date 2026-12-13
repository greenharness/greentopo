---
status: active
branch: prog/follow-ups/t01-emit-error-stdout-contract
repos: [greentopo]
adrs: [decisions:ADR-0021, decisions:ADR-0012]
ticket: greentopo:follow-ups/t01-emit-error-stdout-contract
plan-id: p-01M9PHK6R7SGWEHH0HE9DPBSG8
---
# JSON errors go to stderr

## Review panel

👉 **Decide:** none — approve if a 4.0.0 that moves the `--json` error document to stderr, gated on a relais fix, is right.
📍 greentopo · 2 phases · next: Phase 1. Panel: architect, backend, lang:rust, po, tui, unix (sonnet).
**Changed by review:** a named failure predicate, not `is_error`; `emit_err` survives a dead stderr; a relais ticket gates 4.0.0.
**Verdicts:** 6 approve-with-changes in round 1; unix approve, 5 approve-with-changes in round 2; 16 carried; words 840 → 1047 (×1.25); remove 0, merge 0.
📄 Full reviews: [2026-12-13-json-errors-go-to-stderr.reviews.md](2026-12-13-json-errors-go-to-stderr.reviews.md)

## Picture

```
 greentopo <cmd> --json, the command could not answer (exit 1, 2 or 3)

 today                               after this plan (4.0.0)
 -----                               -----------------------
 stdout: {"ok":false,"exit":3,...}   stdout: (empty)
 stderr: (empty)                     stderr: {"ok":false,"exit":3,...}

 a verdict (exit 0, 4, 5, 6, 7) and the --all-repos map: stdout, unchanged
```

A caller reads the failure from the exit status; the document that explains
it moves to the stream the fleet rule names.

## Context

Ticket t01 of the follow-ups programme: under `--json`, greentopo prints its
error document (`{"ok":false,"exit":N,"error":…,"findings":[…]}`) on stdout.
The fleet rule `cli.output.json-flag` (decisions:ADR-0021) says errors under
`--json` go to stderr and set the exit status. The unix review of t22
(2026-11-27) filed this as a follow-up and kept stdout then, because stdout
was the shipped contract and a move is a major change.

The rule is vendored from the `decisions` pack ("change it there, not here")
and binds every CLI in the fleet. Writing stdout into it would be a fleet
decision for one tool's convenience, made in another repository. The code
can move inside this repository. So the code moves.

Fleet consumers, swept on 2026-12-13:

- relais `parse_greentopo_output` reads `ok:false` from stdout. After the
  move it still returns `ToolFailure` with the exit code, without the
  message. The follow-up is a relais ticket, filed
  through this ticket's report: read the error document from stderr when the
  exit is 1, 2 or 3. 4.0.0 is not released before it merges.
- greencrag `adr.rs` already reads stdout and stderr separately and
  classifies on the exit code.

## Goal

Under `--json`, a command that could not answer (exit 1, 2 or 3) prints its
error document on stderr and nothing on stdout. A caller learns the failure
from the exit status and never has to parse stdout for it. The code agrees
with `cli.output.json-flag`. SEMANTICS and the command reference say so.

## Non-goals

- Verdicts stay on stdout, `unknown` (exit 7) included, with its suggestion.
  A verdict is an answer, not an error (SEMANTICS §14).
- The `--all-repos` map stays on stdout whole. A member that could not load
  is a line in a report, and the map's exit follows `check`'s contract.
- `check --json` keeps its report on stdout: its findings are its result.
- The MCP server is untouched: its stdout is the JSON-RPC channel, and
  `error_json` there is tool content.
- Usage errors are already plain text on stderr. Their format does not change. Exit 2 therefore carries JSON (undeclared scope) or plain text (usage) on stderr; SEMANTICS §12.1 says a caller must not assume stderr is JSON.
- No release in this ticket. The next release is a major, 4.0.0, and the
  fragment says so.

## Code review

- greentopo: backend, lang:rust, unix, architect (tui left out: no human text rendering changes)

## Behaviour

| Command (with `--json`) | Before | After |
|---|---|---|
| any command on an unreadable corpus (exit 3) | error document on stdout, stderr empty | stdout empty, error document on stderr |
| `resolve` on a key the graph cannot answer (exit 3) | stdout | stderr |
| `relevant --scope <undeclared>` (exit 2) | stdout | stderr |
| `traits`, `heads`, `pack`, `migrate` failures through `emit_error` (exit 1 or 3) | stdout | stderr |
| `resolve` verdicts (0, 4, 5, 6, 7) | stdout | stdout, unchanged |
| `show`/`rule`/`history` unknown (exit 7) | stdout | stdout, unchanged |
| `--all-repos` map with an unloadable member | stdout | stdout, unchanged: a named exception in SEMANTICS §12.1; the map exits 1 for an unloadable member, 3 when none loads, as `check` does |
| `--all-repos` or `repos` when discovery itself fails (exit 3) | stdout | stderr |

The document's fields do not change. It is still one line of JSON. Under `--json` stderr carries that one line and no plain `greentopo:` lines; a test parses stderr as a single JSON document.

## Phases

- [ ] Phase 1 — move the document: `crates/greentopo/src/main.rs`.
  `emit_error` writes through a new `emit_err` that, like `emit`, ends
  quietly on a closed stderr (`eprintln!` panics). A `Reply`'s JSON goes to
  stderr when its `exit` is a failure code, one predicate over `E_FAIL`,
  `E_USAGE`, `E_INVALID` (SEMANTICS §14's failure kind; not `is_error`,
  which exit 7 sets too); `cmd_relevant` and `cmd_rule` use it. Tests in
  `crates/greentopo/tests/cli.rs`, one per Verification row, each asserting
  the exit code, an empty silent stream and one parsing JSON line on the
  other.
- [ ] Phase 2 — say it: `SEMANTICS.md` (§12.1 bullet: errors under `--json`
  go to stderr; §15 adds the paragraph on why 4.0.0 is major),
  `docs/commands.md` (the `--json` row), the changelog fragment
  `changes/json-errors-stderr.md` from `amont changelog new` (breaking; it
  names the relais consumer, and the migration: read stderr with `2>`, and
  check the exit status, since `--json | jq` now sees an empty stdout), and
  the ticket's Resolution with
  `status = "closed"` and its `gist:`.

## Verification

| Check | Input | Expected |
|---|---|---|
| unreadable corpus | `greentopo resolve x --json -C <dir with a broken .adr.yaml>` | exit 3, stdout 0 bytes, stderr one line, `jq -e '.ok==false'` |
| undeclared scope | `greentopo relevant --path a --scope nope --json` on a fixture | exit 2, stdout 0 bytes, stderr one JSON line |
| exit 1 | `greentopo heads --write --json` into a read-only directory | exit 1, stdout 0 bytes, stderr one JSON line |
| verdict untouched | `greentopo resolve no.such-key --json` | exit 7, JSON on stdout, stderr 0 bytes |
| closed stderr | the unreadable-corpus case with `2>&-` | exit 3, no panic |
| migrate | `greentopo migrate nowhere --json` | exit 3, stdout 0 bytes, stderr one JSON line |
| tests | the new tests | fail on 3.1.0, pass after; `cargo test --workspace` green |

## Decision log

- 2026-12-13 — the code moves to stderr rather than the rule naming stdout,
  because the rule is a fleet rule vendored from `decisions`, its plain text
  says stderr, and the move is self-contained here. decided-by: agent
  (ADR-0080).
- 2026-12-13 — the relais ticket comes before 4.0.0; the fragment names it.
- 2026-12-13 — only the `ok:false` document moves. Exit-7 `unknown` objects,
  the `--all-repos` map and `check`'s report are results, and stay.

<!-- panel: repos=greentopo adds=contract reviewers=backend,lang:rust,unix,tui,architect,po body-sha=6c57a1dc3b52 -->
