+++
type = "task"
mode = "afk"
status = "open"
blocked_by = ["t02-relais-reads-json-errors-on-stderr"]
repos = ["greentopo"]
+++
# Release greentopo 4.0.0 once relais reads errors on stderr

## Question

greentopo PR #76 moved the `--json` error document to stderr, a breaking
change (SEMANTICS §15, CHANGELOG): the next release is 4.0.0. It is held
until a relais release reads the document from stderr (t02), so relais
does not lose its error messages. Cut 4.0.0 then. Until then, cut no 3.x
release from main: main already carries the breaking change.

## Look at

- `CHANGELOG.md` and `SEMANTICS.md` §15 on origin/main.
- The Resolution of t02-relais-reads-json-errors-on-stderr.md (the relais
  release that carries the reader).
- The `tag-release` skill.

## Answer looks like

- Tag v4.0.0 on greentopo, its release published, and the relais release
  from t02 named as the one that reads it, in the Resolution.
