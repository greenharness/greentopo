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
`ToolFailure` with the exit code but loses the message. Make it read stderr
when the exit is 1–3, and fall back to the exit code when stderr is not JSON
(a usage error is plain text). This must land, and ship in a relais release,
before greentopo 4.0.0 is released.

## Look at

- `parse_greentopo_output` in the relais repository (and its tests).
- greentopo `SEMANTICS.md` §12.1, §14 and §15; greentopo PR #76.
- The Resolution of t01-emit-error-stdout-contract.md.

## Answer looks like

- A merged relais PR: under exit 1–3, the error message comes from the
  stderr JSON document; non-JSON stderr falls back to the exit code; exit 0
  and 7 still read stdout. Tests cover each branch.
- A relais release carrying it, named in the Resolution.
