# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: e01a67d (T5 recorded; this rewrite is in the commit after it, "T6 and T7")

## Where the build is

Live: b89ae4a (T4). T6 answered by analysis (R2.27): reconstruction experiment, report, and a paper outside the project in `../cube-circles-paper/`. T7 built and not deployed: release, delegation and carry-over of commitments as switches off by default (R2.28); experiment in R2.30. Full check passed in three engines; 64 of 64 breaks caught; 112 tests.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; `DESIGN.md` as built (T4 section), departures in `SECOND-ORDER.md` R2.1 to R2.30.
- Rule 27 governs the observer, the Traceability tab and the paper's audit framing: an inference game only.
- The T7 switches stay off on the page until the observer counts money off the links (R2.29).

## What is next

1. The person's reading of R2.27 to R2.30 and the paper.
2. If delegation goes on the page: count off-link money in `observer::read`, glossary entries, a browser step, then deploy.

## Files to reopen

- `crates/core/src/econ.rs`: `Params` (T2, T4, T7 switches), `required_purchase`, `commit`, `delegate_for`, `would_release`.
- `crates/core/src/observer.rs`: `read`, `allocate`, `traceability`.
- `../cube-circles-paper/main.tex`, `results-figures.tex`, `experiment/`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
