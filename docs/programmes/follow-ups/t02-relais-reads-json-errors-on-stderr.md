+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["relais"]
+++
# relais reads greentopo's --json error document from stderr

## Question

Since greentopo PR #76 (t01), a `--json` command that fails (exit 1, 2 or 3)
writes its one-line error document on stderr and leaves stdout empty. relais
`parse_greentopo_output` still reads the document from stdout: it returns
`ToolFailure` with the exit code but loses the message. On exit 1–3, make
it read the stderr JSON document first, then the stdout JSON document
(greentopo 3.x, which relais keeps meeting until 4.0.0 is everywhere), then
fall back to the exit code (a usage error is plain text). This must land,
and ship in a relais release, before greentopo 4.0.0 is released.

Also check the other fleet readers of a greentopo `--json` error document:
greenspotter `src/greentopo.rs` and greengate `greengate-fleet/src/fix.rs`
(greenbelay and greencrag already read stderr). File a ticket for each that
reads stdout. Note whether relais's minimum greentopo version
(`tool_versions`) should move.

## Look at

- `parse_greentopo_output` in the relais repository (and its tests).
- greentopo `SEMANTICS.md` §12 (the `--json` bullet), §14 and §15;
  greentopo PR #76.
- The Resolution of t01-emit-error-stdout-contract.md.

## Answer looks like

- A merged relais PR: under exit 1–3, the error message comes from the
  stderr JSON document, else the stdout one (3.x), else the exit code;
  exits 0 and 4–7 (every verdict) still read stdout. Tests cover each
  branch, the 3.x case (document on stdout, stderr empty) included.
- The other fleet readers checked, with a ticket for each one that reads
  stdout.
- A relais release carrying it, named in the Resolution.
