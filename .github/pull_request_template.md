## What does this change?

<!-- A short description of the problem and how the pull request solves it. -->

## How was it tested?

<!-- OS, commands run, scenario (demo mode, real network, unit tests…). -->

## Checklist

- [ ] `cargo fmt --all` has been run
- [ ] `cargo clippy --all-targets -- -D warnings` passes
- [ ] `cargo test --locked` passes
- [ ] Tests were added or updated for the changed behaviour
- [ ] A line was added under `## [Unreleased]` in `CHANGELOG.md`
- [ ] No new telemetry or unsolicited network access was introduced
- [ ] No new `unsafe` block, or it has a `SAFETY:` comment
- [ ] Screen changes include a screenshot (demo mode, `ARPWISE_DEMO=1`)
