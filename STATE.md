# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 49acc6a on `main` (T6 to T8; `research-t8` fast-forwarded into `main`), baseline tag `research-baseline-1043edc`.

## Where the build is

Live: 49acc6a (T8), deployed 2026-12-01 on Sam's word; every T7 and T8 switch is off, so the page plays as T4 did. T8 (research for the paper after the NetSci submission): two research settings in the core, `schedule` and `link_activation`, off by default (R2.31). With them off, the historical experiments replay byte for byte (R2.33). The research harness, data and analysis live outside the project in `../cube-circles-paper/research/` (REPRODUCE.md there). 68 of 68 breaks caught; 116 tests.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; departures in `SECOND-ORDER.md` R2.1 to R2.34.
- Rule 27 governs the observer, the Traceability tab and the paper: an inference game only.
- The T7 switches stay off on the page until the observer counts money off the links (R2.29). The T8 settings are research only; the page's contact drawing (`view.rs`) assumes the published schedule.

## What is next

1. The person's reading of R2.34 (audit) and the research results in `../cube-circles-paper/research/results-summary.md`.
2. Whether to merge `research-t8` into `main` (nothing on the page changes either way).

## Files to reopen

- `crates/core/src/econ.rs`: `Params` (T7, T8 settings), `schedule_links`, `active_links`, `commit`.
- `crates/core/src/layout.rs`: `links`, `links_with`.
- `../cube-circles-paper/research/`: `REPRODUCE.md`, `audit.md`, `protocol.md`, `HANDOFF-STATUS.md`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
