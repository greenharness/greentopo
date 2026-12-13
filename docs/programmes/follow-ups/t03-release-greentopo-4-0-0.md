+++
type = "task"
mode = "afk"
status = "closed"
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

## Resolution

gist: greentopo 4.0.0 ships the `--json` error document on stderr; relais v0.111.0 is the release that reads it.

- The relais release that reads the document from stderr, then stdout, is
  **relais v0.111.0** (PR #938, tag on `bf1cde3`, release workflow
  success), from t02.
- The bump PR (this branch) sets `Cargo.toml` and `Cargo.lock` to 4.0.0
  and moves the Breaking note under `## v4.0.0`, with a migration that
  branches on the exit status; the 4.0.0 build was checked: exit 3 leaves
  stdout empty and the document on stderr, verdicts (exit 0, 7) stay on
  stdout, a usage error is plain text on stderr.
- `v4.0.0` is tagged on this PR's merge commit after a `workflow_dispatch`
  dry run on main, by `amont land --tag v4.0.0`; the release run and its
  published artifacts are recorded in the PR.
- Plan: `docs/plans/2026-12-13-release-greentopo-4-0-0.md`.
