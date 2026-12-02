# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 8276e43 on `main` (T9), baseline tag `research-baseline-1043edc`.

## Where the build is

Live: 1f267e9 (T9), deployed 2026-12-01 on Sam's word; live browser check passed in three engines. T9 adds a Rules panel on the About tab: the published rules stay the default, and `rules=delegation` switches all three runs to rigid commitments (carry-over, delegation, budget `LEAN_BUDGET` 32,000; R2.36). The observer counts money off the links as misplaced, unchanged under the published rules (R2.35); the page's words and cube map follow (R2.37). 79 of 79 breaks caught. T8 (research for the paper after the NetSci submission): two research settings in the core, `schedule` and `link_activation`, off by default (R2.31). With them off, the historical experiments replay byte for byte (R2.33). The research harness, data and analysis live outside the project in `../cube-circles-paper/research/` (REPRODUCE.md there). 68 of 68 breaks caught; 116 tests.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; departures in `SECOND-ORDER.md` R2.1 to R2.34.
- Rule 27 governs the observer, the Traceability tab and the paper: an inference game only.
- Release stays off on the page; carry-over and delegation are on only under the Rules panel's second set (T9; R2.29 closed). The T8 settings are research only; the page's contact drawing (`view.rs`) assumes the published schedule.

## What is next

1. The person's reading of the T9 strings (foot of `SECOND-ORDER.md`) and of R2.34 (audit) and the research results in `../cube-circles-paper/research/results-summary.md`.
2. A delegated payment to another cube is not drawn on the map (R2.37).

## Files to reopen

- `crates/core/src/econ.rs`: `Params` (T7, T8 settings), `set_delegation`, `LEAN_BUDGET`, `commit`.
- `crates/core/src/observer.rs`: `read` (money off the links); `crates/core/tests/delegation.rs`.
- `crates/core/src/layout.rs`: `links`, `links_with`.
- `../cube-circles-paper/research/`: `REPRODUCE.md`, `audit.md`, `protocol.md`, `HANDOFF-STATUS.md`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
