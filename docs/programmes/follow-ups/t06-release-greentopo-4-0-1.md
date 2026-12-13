+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = ["t04-npm-trusted-publishing", "t05-npm-package-settings"]
repos = ["greentopo"]
+++
# Release greentopo 4.0.1 so npm carries the 4.x line

## Question

v4.0.0 is on GitHub, crates.io and the Homebrew tap, but not on npm (still
3.1.0): its publish failed on an expired token, and a rerun at the v4.0.0
tag would run the old, token-based workflow. The person chose (2026-12-13)
to leave 4.0.0 off npm and cut 4.0.1 from main once trusted publishing is
in place. Cut it with the `tag-release` skill.

## Look at

- `CHANGELOG.md` on origin/main and the `changes/` fragments, if any.
- The Resolutions of "Publish greentopo to npm by trusted publishing, with
  no token" and "Set trusted publisher and 2FA on greentopo's npm
  packages".
- Release run 49080896416 (v4.0.0) for the jobs that already passed.

## Answer looks like

- Tag v4.0.1, its release run green on every job, "publish to npm"
  included; `npm view @greenharness/greentopo version` prints 4.0.1 and
  each platform package carries 4.0.1 with provenance.
- The changelog says 4.0.0 was not published to npm.
- The Resolution names the run, the tag sha and the published versions,
  and reminds the person to delete the `NPM_TOKEN` secret.

## Resolution

gist: greentopo 4.0.1 is released and on npm (all seven packages, with provenance) by trusted publishing; 4.0.0 stays off npm.

Tag `v4.0.1` on `47a450e` (PR #84, plan `docs/plans/2026-12-13-release-greentopo-4-0-1.md`);
release run 49140400574 concluded success on every job, "publish to npm"
included. `@greenharness/greentopo` and its six platform packages read
4.0.1 on npm, each with attestations. `CHANGELOG.md` says 4.0.0 was not
published to npm. 4.0.1 carries the same code as 4.0.0.

Your step: `gh secret delete NPM_TOKEN -R greenharness/greentopo` — because the
token is no longer used and the publish now needs none.
