# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 130460f (T3 deployed; this rewrite is in the commit after it, "Live (T3)")

## Where the build is

T3 live (build 6aafce5805ee, checked against the live address in three engines; journal version 5): holdings as shares of all money by default, a Shares / Coins switch (R2.19). Full check passed in three engines; 101 tests; 52 of 52 breaks caught. T2 (the money rules, R2.16) is live. Analyses for the person: where the money goes (https://claude.ai/artifact/XTthGcQ3E6XJcKB65r4ob3), why total money levels off (https://claude.ai/artifact/JaAHeNNicyvcEPKrjKUPUg); who ends up with it is R2.21. R2.20 corrects R2.17's founders' figures. Journal: *your fixes* `2026-11-28-shares`.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; `DESIGN.md` as built, departures in `SECOND-ORDER.md` R2.1 to R2.21.
- R2.1 and R2.17 are the person's.
- Scratch measurements of shares use millionths, never `World::share_of` (permille) (R2.20).
- Screenshots: WebKit with `caret="initial"`; wait on `body[data-week=...]` (CSP).

## What is next

1. The person's reading of R2.17 and R2.21; new requests become T4 onwards.
2. To redeploy: commit, `./scripts/publish.sh`, `BUILDER_ORIGIN=https://sgilson7.github.io/cube-circles .venv/bin/python tests/browser/check.py`, a *live* entry, Live now, republish the journal.

## Files to reopen

- `crates/core/src/view.rs`: `Session::held`, `held_chart`, `share_text` (grep them); controls in `ui()`.
- `crates/core/src/econ.rs`: `Params` (T2 switches), `World::step`, `outside_market`.
- `tests/browser/interactions.py`, `tests/breaks.json`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
