# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: eeafe53 (deployed; this rewrite is in the commit after it, "Live (T1)")

## Where the build is

T1 done and live: https://sgilson7.github.io/cube-circles/ from `sgilson7/cube-circles` (gh-pages, build 7a02ce15fac7). Full check and the live browser check passed in three engines; 95 tests; 45 of 45 breaks caught. Journal: First build page, *live* entry, Live now, republished (version 3). Waiting on the person: R2.1, and their friends' first use.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; `DESIGN.md` as built, departures in `SECOND-ORDER.md` R2.1 to R2.14.
- R2.1: the browser check allows exactly one worker, `worker.js` (person row).
- Screenshots: WebKit with `caret="initial"` (R1.3, R2.2); wait on `body[data-week=...]`, not `wait_for_function` (CSP).

## What is next

1. The person's reading of R2.1 and the defaults (HANDOFF.md, The next action); new requests become T2 onwards.
2. To redeploy: commit, `./scripts/publish.sh`, `BUILDER_ORIGIN=https://sgilson7.github.io/cube-circles .venv/bin/python tests/browser/check.py`, a *live* entry, Live now, republish the journal.

## Files to reopen

- `crates/core/src/api.rs` (Session, `apply` holds every action), `crates/core/src/view.rs` (one fn per tab), `crates/core/src/econ.rs` (`World::step`).
- `tests/browser/interactions.py`, `tests/breaks.json`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
