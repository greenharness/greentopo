+++
type = "task"
mode = "afk"
status = "open"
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
