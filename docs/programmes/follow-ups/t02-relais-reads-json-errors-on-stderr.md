+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: relais v0.111.0 reads greentopo's `--json` error document from stderr, then stdout (3.x); no other fleet reader needed a ticket.

- relais PR #937 (merged): in `parse_greentopo_output`, exits 0 and 4–7
  are verdicts, read from stdout. Any other exit is a `ToolFailure` with
  the process exit code. Its message comes from the first of:
  - the stderr error document (scanned from the last line back);
  - the stdout document (3.x);
  - the first non-empty stderr line (a usage error);
  - the unparseable-stdout wording.

  greentopo's text is cut to 200 characters, then its control and
  bidi characters are escaped. Tests cover each branch: the 3.x case,
  stderr winning over stdout, and a fake `greentopo` through the real
  caller that fails if the two streams are swapped. greentopo main (with
  PR #76) was checked on a broken corpus: it exits 3 with stdout empty
  and the one-line document on stderr.
- Released in relais **v0.111.0** (PR #938, tag on `bf1cde3`). That is
  the relais release t03 names; greentopo 4.0.0 can follow.
- Other readers, none reads the document from stdout, so no ticket:
  - greenspotter `src/greentopo.rs`: `process::run` reports the first
    stderr line when greentopo fails.
  - greengate `greengate-fleet/src/greentopo_hook.rs` (what `fix.rs`
    calls): runs `hook install` without `--json` and reads stderr first.
  - relais `context/guidance.rs` (`rules`, `relevant`, `candidates`):
    reports only `greentopo exit N`.
- `tool_versions` should not move: it only records the version. relais
  enforces no greentopo minimum, and v0.111.0 reads 3.x and 4.x alike.
- Plan: relais `docs/plans/2026-12-13-greentopo-errors-on-stderr.md`.
