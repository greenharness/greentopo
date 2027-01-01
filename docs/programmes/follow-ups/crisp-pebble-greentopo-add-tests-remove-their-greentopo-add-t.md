+++
type = "task"
mode = "afk"
status = "open"
blocked_by = []
repos = ["greentopo"]
+++
# greentopo add tests remove their greentopo-add tmp dirs

## Question
The tests in `crates/greentopo/src/add.rs` create `greentopo-add-*`
directories in `$TMPDIR` and leave them: 40 were found on 2027-01-01, the
newest from 2027-01-01. Make the tests remove their own directory (a guard
that drops, as f565 did for the other suites) and check that a test run leaves
none.

## Answer looks like

A PR to greentopo after which a test run leaves no `greentopo-add-*` entry.

Filed by the tender-frog fold.
