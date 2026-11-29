# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 51757a7 (T2 deployed; this rewrite is in the commit after it, "Live (T2)")

## Where the build is

T2 built: the three money rules (R2.16), switches `plan_output`, `smooth_price`, `market_rounds` in `Params`, on by default. Full check passed in three engines; 99 tests; 49 of 49 breaks caught. Twenty-year measurements in `MEASUREMENTS.md` (T1 rules against T2 rules, 8 seeds). Live at https://sgilson7.github.io/cube-circles/ (build 04c9aa26b90d), checked against the live address in three engines; journal *live* entry and Live now written, republished (version 4). Report for the person: https://claude.ai/artifact/XTthGcQ3E6XJcKB65r4ob3. Journal: *your fixes* entry `2026-11-28-money-rules`.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; `DESIGN.md` as built (T2 notes in The week, steps 2, 6, 10), departures in `SECOND-ORDER.md` R2.1 to R2.18.
- R2.1 and R2.17 are the person's: the one-worker check; whether the group wants a world where the chat's claims hold.
- Screenshots: WebKit with `caret="initial"` (R1.3, R2.2); wait on `body[data-week=...]`, not `wait_for_function` (CSP).

## What is next

1. The person's reading of R2.17; new requests become T3 onwards.
2. To redeploy: commit, `./scripts/publish.sh`, `BUILDER_ORIGIN=https://sgilson7.github.io/cube-circles .venv/bin/python tests/browser/check.py`, a *live* entry, Live now, republish the journal.

## Files to reopen

- `crates/core/src/econ.rs`: `Params` (T2 switches), `price_step`, `World::step` step 2, `outside_market`.
- `crates/core/src/api.rs` (Session, `apply`), `crates/core/src/view.rs` (one fn per tab).
- `tests/browser/interactions.py`, `tests/breaks.json`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
