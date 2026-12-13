+++
type = "task"
mode = "hitl"
status = "closed"
blocked_by = []
repos = ["greentopo"]
+++
# Set trusted publisher and 2FA on greentopo's npm packages

## Question

Trusted publishing (the ticket "Publish greentopo to npm by trusted
publishing, with no token") works only once each package names the
workflow on npmjs.com. Only the person can do this: it needs their npm
login and 2FA code. Checklist for the person:

1. Make sure 2FA is enabled on the npm account (npmjs.com, Account,
   Two-Factor Authentication).
2. For each of the 7 packages, `@greenharness/greentopo`,
   `@greenharness/greentopo-darwin-arm64`, `-darwin-x64`,
   `-linux-arm64-gnu`, `-linux-x64-gnu`, `-linux-x64-musl`, `-win32-x64`:
   - Settings, Trusted Publisher, GitHub Actions: organization
     `greenharness`, repository `greentopo`, workflow `release.yaml`, no
     environment.
   - Settings, Publishing access: "Require two-factor authentication and
     disallow tokens".
3. After the 4.0.1 publish succeeds: `gh secret delete NPM_TOKEN -R
   greenharness/greentopo`.

The agent closes this ticket when the person says it is done.

## Resolution

gist: the person set the trusted publisher and 2FA-only access on the npm packages (2026-12-13).

Step 3 (`gh secret delete NPM_TOKEN`) stays open until the 4.0.1 publish succeeds; the release ticket carries it.
