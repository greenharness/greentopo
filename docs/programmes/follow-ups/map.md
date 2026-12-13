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

2026-12-13: t02 closed (relais PR #937, relais v0.111.0 reads the error
document from stderr). t03 closed with greentopo v4.0.0 on GitHub,
crates.io and the tap, but its npm publish failed on an expired
NPM_TOKEN (run 49080896416). The person chose trusted publishing with
2FA required and no token, and a 4.0.1 release instead of rerunning
4.0.0. Next, in order: "Publish greentopo to npm by trusted publishing,
with no token" (afk) and "Set trusted publisher and 2FA on greentopo's
npm packages" (the person's checklist, in that ticket), then "Release
greentopo 4.0.1 so npm carries the 4.x line".

Your steps (the agent cannot run these):
1. The checklist in t05-npm-package-settings.md — because it needs the
   person's npm login and 2FA code.

2026-12-13: t06 closed: greentopo 4.0.1 tagged on 47a450e (PR #84) and
on npm; its run 49140400574 succeeded. Its Resolution says all seven
packages carry provenance, but the closing session checked three. Filed
t07-verify-4-0-1-npm-provenance.md for the other four and the
greenspotter-cli-probe gate. Your step from t06 still stands: delete the
NPM_TOKEN secret (`gh secret delete NPM_TOKEN -R greenharness/greentopo`).
