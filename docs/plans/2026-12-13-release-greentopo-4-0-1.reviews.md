# Full reviews: release greentopo 4.0.1

- backend: round 1 approve-with-changes (PUBLISH_NPM gate, partial publish, attestations); round 2 approve.
- lang:rust: round 1 approve-with-changes (lock/changelog checks, recovery); round 2 approve.
- tui, unix: round 1 approve-with-changes (tag/version check, run conclusion); not re-run, findings applied.
- carried into implementation: Phase 2 text could name the pre-tag checks; confirm the already-published branch lets `rerun --failed` pass.
