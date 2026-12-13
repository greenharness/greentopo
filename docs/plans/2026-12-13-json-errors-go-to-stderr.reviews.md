# Full reviews: JSON errors go to stderr

Panel on sonnet, two rounds; backend and lang:rust re-ran once more on a
wrong-statement fix (the `--all-repos` map exits 1, not 3, for an unloadable
member).

## Round 1

- architect — approve-with-changes (19k, 18 s). 1 high: relais ticket
  ordering, accepted. 2 medium: key on `ok:false`, rejected (`is_error` is set
  by exit 7; §14 failure kind as a named predicate). 3 low: an `E_FAIL` test,
  accepted. 4 low: no change.
- backend — approve-with-changes (21k, 24 s). 1 relais ordering, 2 more
  verification rows, 3 observable tests, 4 exit 2 carries two formats,
  5 stderr purity: all accepted.
- lang:rust — approve-with-changes (26k, 31 s). 1 predicate on named
  constants, 2 tests per `emit_error` family, 3 discovery-failure row,
  4 tests parse stderr: accepted. 5 note no stale test: rejected (covered).
- po — approve-with-changes (15k, 17 s). 1 relais ticket gates 4.0.0,
  4 `--all-repos` exception named, 5 fixture rows, 6 panel placeholder:
  accepted. 2 post-release measurement: rejected (no release here, no
  ledger). 3 decided-by the person: rejected (approved drive, ADR-0080).
- tui — approve-with-changes (15k, 14 s). 1 stderr format, 2 helper range,
  3 relais migration line, 4 one-line and exit assertions, 5 verdict stderr
  empty: accepted; tui stays out of code review (no text rendering change).
- unix — approve-with-changes (17k, 17 s). 1 one JSON line on stderr,
  2 `emit_err`, 4 migration line, 5 exit on every row: accepted. 3 numeric
  range: rejected as stated, same as architect 2.

## Round 2

- architect — approve-with-changes (23k, 11 s). Carried: relais parser falls
  back to the exit code when stderr is not JSON; §12.1 says an exit-3 map
  with empty stderr is the answer.
- backend — no blocker (28k, 15 s), then resolved on the fix (30k, 58 s).
  Carried: discovery-failure and map rows in tests, the exit-2 sentence in
  §12.1, a write failure that holds under root, the Goal names the map
  exception.
- lang:rust — no blocker (31k, 13 s), then resolved on the fix (32k, 54 s).
  Carried: `heads` target that fails under root; the dead-stderr test uses a
  dropped pipe reader (`2>&-` is reopened as /dev/null by std); a map test.
- po — approve-with-changes (19k, 9 s). Carried: name the relais ticket in
  the fragment; its acceptance criterion; the root-proof write failure.
- tui — approve-with-changes (20k, 13 s). Carried: the map never goes
  through the helper, pinned by a test; root-proof write failure; §12.1 says
  to treat a non-JSON stderr as a usage error.
- unix — approve (21k, 11 s). Carried: root-proof write failure; a sentence
  on the map exception.
