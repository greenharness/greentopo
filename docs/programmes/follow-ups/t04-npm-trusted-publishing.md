+++
type = "task"
mode = "afk"
status = "closed"
blocked_by = []
repos = ["greentopo"]
+++
# Publish greentopo to npm by trusted publishing, with no token

## Question

The v4.0.0 release run (49080896416) failed only on "publish to npm": the
long-lived `NPM_TOKEN` returned E401 (npm caps write tokens at 90 days). A
token also bypasses the account's 2FA. The person chose (2026-12-13) to
switch to npm trusted publishing, as greengate did, and to require 2FA and
disallow tokens on every package. Change the `publish-npm` job of
`.github/workflows/release.yaml` so the workflow's OIDC token is the only
credential.

## Look at

- greentopo `.github/workflows/release.yaml`, job `publish-npm`: the
  `NODE_AUTH_TOKEN`/`NPM_TOKEN` env, the empty-token check, the `npm whoami`
  check, the E403 hint that talks about granular and classic tokens, the
  `registry-url` on `setup-node`, and the `PUBLISH_NPM` comment and the
  summary row that names `NPM_TOKEN` (around line 301).
- greengate `.github/workflows/release.yaml`, job `publish-npm` (about line
  575 on): no `registry-url` (it writes an .npmrc with a placeholder token),
  `npm install -g npm@11.6.2` (trusted publishing needs npm 11.5.1 or later;
  node 22 ships npm 10), `id-token: write` as the whole credential.
- `npm_packaging.rs` tests that read the workflow, if any assert on the
  token steps.

## Answer looks like

- A merged greentopo PR: `publish-npm` has no `NPM_TOKEN`, no `whoami`,
  no `registry-url`; it installs npm 11.6.2 or later and keeps
  `--provenance`, the publish order and the idempotent "already published"
  branch. A 403 or 404 hint now says the package must name
  `greenharness/greentopo` `release.yaml` as its trusted publisher.
- The comments and the summary row name trusted publishing, not a token.
- No release is cut here: the 4.0.1 release is its own ticket.

## Resolution

gist: publish-npm now publishes by OIDC trusted publishing: no NPM_TOKEN, whoami or registry-url, npm 11.6.2, 403/404 hint names the trusted publisher.

The PR changes the `publish-npm` job and the channels summary row in
`.github/workflows/release.yaml`
(plan `docs/plans/2026-12-13-npm-trusted-publishing.md`). Publish order,
`--provenance` and the "already published" branch are unchanged. The OIDC
publish is unverified until the 4.0.1 release (t06): t05 has set each
package's trusted publisher. Any later check run against an existing tag must
target one that is already fully published. All seven packages, root
included, must name the workflow before `PUBLISH_NPM` stays set.
