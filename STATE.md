# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: 8190891 (this rewrite is in the commit after it, "First build (T1)")

## Where the build is

T1 built: idea 1 with the founders' bet and the outside observer, the page in a worker, 95 tests, 45 of 45 breaks caught. Next: the full check, the public repository `sgilson7/cube-circles`, GitHub Pages, the browser check against the live address, the *live* journal entry, the journal republished.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`; `DESIGN.md` as built, departures in `SECOND-ORDER.md` R2.1 to R2.14.
- R2.1: the browser check allows exactly one worker, `worker.js` (person row).
- Screenshots: WebKit with `caret="initial"` (R1.3, R2.2); wait on `body[data-week=...]`, not `wait_for_function` (CSP).

## What is next

1. `./scripts/check.sh`, commit, `gh repo create sgilson7/cube-circles --public --source . --push`, enable Pages on `gh-pages`, `./scripts/publish.sh`.
2. `BUILDER_ORIGIN=https://sgilson7.github.io/cube-circles .venv/bin/python tests/browser/check.py`.
3. Journal: screenshots entry and *live* entry, Live now page, republish (README there says how).

## Files to reopen

- `crates/core/src/api.rs` (Session, `apply` holds every action), `crates/core/src/view.rs` (one fn per tab), `crates/core/src/econ.rs` (`World::step`).
- `tests/browser/interactions.py`, `tests/breaks.json`.

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
