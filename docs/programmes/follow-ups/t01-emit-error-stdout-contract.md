+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greentopo"]
+++
# `emit_error` prints the --json error document on stdout

## Question

`emit_error` prints the `--json` error document on stdout. The rule
`cli.output.json-flag` says errors go to stderr. Which is right? Decide at
the next major whether the document moves to stderr, or whether the rule
records stdout as the contract.

## Look at

- `emit_error` in `src/`.
- The rule `cli.output.json-flag` (`greentopo rule cli.output.json-flag`).
- The unix review of t22 (2026-11-27).

## Answer looks like

- A recorded decision: the error document moves to stderr, or the rule
  states stdout. Either way the rule and the code agree.

## Resolution

gist: the `--json` error document moves to stderr (4.0.0); the fleet rule stands and the code now agrees with it.

decided-by: agent (ADR-0080); reopen: set status = "open" in docs/programmes/follow-ups/t01-emit-error-stdout-contract.md

- The rule `cli.output.json-flag` is a fleet rule vendored from the
  `decisions` pack and says stderr; writing stdout into it would be a fleet
  decision made for one tool. So the code moved: `emit_error` and the
  `relevant`/`rule` replies write the error document to stderr when the exit
  is a failure code (1, 2 or 3, SEMANTICS §14), and stdout stays empty.
- Verdicts, `unknown` (exit 7) included, and the `--all-repos` map stay on
  stdout; SEMANTICS §12 (the `--json` bullet) names the map as the one exception.
- Breaking, so the next release is 4.0.0 (SEMANTICS §15, CHANGELOG).
- Plan: `docs/plans/2026-12-13-json-errors-go-to-stderr.md`.
- Follow-up before 4.0.0 is released: relais `parse_greentopo_output` reads
  the error document from stderr when the exit is 1–3, falling back to the
  exit code when stderr is not JSON (a usage error is plain text).
