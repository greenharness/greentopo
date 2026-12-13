+++
status = "standing"
+++
# greentopo: follow-ups found while doing other work

## Destination

Every follow-up a session noticed outside its own task is either answered
or closed as not worth doing. Reached when no ticket here is open.

## Notes

- Filed from a session's inbox at its boundary (worktree-task Handoff), one
  task ticket per line.

## Decisions so far

- [`emit_error` prints the --json error document on stdout](t01-emit-error-stdout-contract.md):
  the error document moves to stderr (4.0.0); the fleet rule stands.

## Not yet specified

- None.

## Out of scope

- Anything not noticed while doing other work.

## Handoff

2026-12-13: t01 closed by greentopo PR #76 (errors under --json go to
stderr, breaking). Its follow-ups are filed: t02 (relais reads stderr),
then t03 (release greentopo 4.0.0), which waits on t02. The map has no
front matter, so the tick skips it; drive it by hand (claim, then launch).
