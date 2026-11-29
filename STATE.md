# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: b89ae4a (T4 deployed; this rewrite is in the commit after it, "Live (T4)")

## Where the build is

T4 built: four rules under which the chat's claims hold (R2.22 to R2.24) and a Traceability tab (R2.25). Full check passed in three engines; 60 of 60 breaks caught. T5 answered by analysis (R2.26).

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; `DESIGN.md` as built (T4 section), departures in `SECOND-ORDER.md` R2.1 to R2.25.
- R2.1 is the person's. Rule 27 governs the Traceability tab: an inference game only.
- Scratch measurements of shares use millionths (R2.20).

## What is next

1. T5 done as analysis (R2.26, report https://claude.ai/artifact/E7jDg6NBWM6WZqaJvs3JiF). The scratch search is outside the project; nothing deployed for T5.
2. The person's reading of R2.24 and R2.26; scenarios in the address would be T6 if asked.

## Files to reopen

- `crates/core/src/econ.rs`: `Params` (T2 and T4 switches), `felt_quality`, `capacity`, `required_size`, `optional_purchases`, `visibility_now`.
- `crates/core/src/observer.rs`: `traceability`, `entropy_milli`, `log2_milli`.
- `crates/core/src/view.rs`: `trace`, `held`, `held_chart`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
