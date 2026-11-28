# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: (set by the commit that follows this rewrite; see `git log -1`)

## Where the build is

Stage 2 done, stopped at stage 3. The journal's opening entry, "The ten ideas" page and the plan entry are written (`../cube-circles-journal/index.html`); `PLAN.md` has 17 rows. No code. Waiting for the person's answers to CC-Q1 to CC-Q6.

## Decisions in force

- R1.1: stop after the plan this round; from the next round the plan is approved in advance and deploys to GitHub Pages are granted once `./scripts/check.sh` passes.
- Defaults the plan is built on: CC-Q1 A (idea 1 + modes 2 and 3 + commitment form), CC-Q2 A (8 and 8), CC-Q3 A (outside customers), CC-Q4 A (GitHub Pages), CC-Q5 A (reference price), CC-Q6 A (weekly at every level).
- Rules CC-1 to CC-19 are in the opening entry; none is in `CLAUDE.md` yet (they move there on the answers).
- R1.4 one worker; R1.5 no browser storage; R1.6 the visibility rule rests on a reading.
- The friends are never named; credit "a friend's group-chat idea".

## What is next

1. Read the answers (journal page store or a pasted line), record with `python3 tools/journal/decisions.py --answers "..."`, write an *agreed* entry, TRIAGE rows for non-defaults, move lasting rules into `CLAUDE.md`.
2. PLAN.md rows 1 to 17 in order: glossary, `MEASUREMENTS.md`, rng.rs from `../builder/kits/realtime/crates/core/src/rng.rs`.

## Files to reopen

- `PLAN.md` (whole table, 17 rows)
- `../cube-circles-journal/decisions.json`
- `../cube-circles-journal/draw/ideas.py` (the pictures)
- `SECOND-ORDER.md` rows R1.1 to R1.6

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
