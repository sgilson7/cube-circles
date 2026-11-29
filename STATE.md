# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 0244aff (T3 live as 130460f); T4 is committed after this rewrite, then published

## Where the build is

T4 built: four rules under which the chat's claims hold (R2.22 to R2.24) and a Traceability tab (R2.25). Full check passed in three engines; 60 of 60 breaks caught. Next request in hand: T5, two optimization searches (healthiest economy; most centralised wealth), as analysis in scratch programs over `tool_core`.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; `DESIGN.md` as built (T4 section), departures in `SECOND-ORDER.md` R2.1 to R2.25.
- R2.1 is the person's. Rule 27 governs the Traceability tab: an inference game only.
- Scratch measurements of shares use millionths (R2.20).

## What is next

1. Publish T4: `./scripts/publish.sh`, live check, *live* entry, Live now, republish the journal, HANDOFF's commit.
2. T5: the two searches; a report for the person.

## Files to reopen

- `crates/core/src/econ.rs`: `Params` (T2 and T4 switches), `felt_quality`, `capacity`, `required_size`, `optional_purchases`, `visibility_now`.
- `crates/core/src/observer.rs`: `traceability`, `entropy_milli`, `log2_milli`.
- `crates/core/src/view.rs`: `trace`, `held`, `held_chart`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
