# T123 — `@writer/doc` 0.7.0: the package version wherever it is named; no behaviour change

**Status: done (branch `claude/m9-defaults`, 2026-11-23).** writer v0.4.0 ships `@writer/doc`
0.6.0 (PR #92, the owner's choice on 2026-11-23), so M9's defaults go to a new version before
T108 changes what the package renders.

| | |
|---|---|
| Milestone | M9 |
| Size | S |
| Depends on | T107 |
| Parallel-safe with | T106 (wave 27; no shared file) |
| Files you own | the package-version occurrences of `0.6.0` that T107 wrote: the 46 files of `6649c87c` |

## Goal
The embedded Typst package is `@writer/doc` version `0.7.0` everywhere, before T108 changes its
behaviour, as T107 did for 0.6.0. Only the version changes: a released package's output never
changes under its own version.

## Steps
Replay T107's commit with `0.6.0` → `0.7.0` (and its `0.5.0` lines → `0.6.0`).

## Acceptance criteria
1. `git grep -c '@writer/doc:0\.7\.0' -- tests/snapshots | wc -l` prints `22`, and
   `tests/snapshots/typst_frontend__unsupported-diagnostics.snap` names `embedded version 0.7.0`.
2. `git grep -n 'writer/doc:0\.6\.0' -- src assets tests examples docs/guide` prints nothing.
3. Every other snapshot is byte-identical.
4. `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo test`,
   `RUSTDOCFLAGS="-D warnings" cargo doc --no-deps` pass.
