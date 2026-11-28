# State

The project's long-term memory, at most two pages. Rewrite it at each milestone (a stage boundary, a finished feature, a deploy) and before a handoff. After a compaction or in a new session, read this file and ask `tools/ask.py` for cards; do not re-read files it already summarises. `scripts/context_check.py` checks its size, its commit and the cards it cites.

Commit: see `git log -1` (the commit that carries this rewrite: "Answers agreed, T1, DESIGN.md").

## Where the build is

Stage 3 done: all six journal answers are the defaults (recorded in `../cube-circles-journal/answers.json`, *agreed* entry `2026-11-28-agreed`). T1 is the person's request: build idea 1 + founders + observer and publish to GitHub Pages under their account (sgilson7), with a page to watch a seed, pause, inspect down to a person, see transactions and rankings. Plan approved; build without stopping. No code yet.

## Decisions in force

- CC-Q1..Q6 all A; rules 26 to 33 in `CLAUDE.md`.
- `DESIGN.md` is the build design (layout, the week's order, bounds, observer, results, views). Follow it; record departures in `SECOND-ORDER.md`.
- R1.3: use WebKit for journal screenshots. R1.4 one worker. R1.5 no storage.
- Journal is a private artifact: https://claude.ai/artifact/6eWz6wS6uhBnDnRRCJ46qp — rebuild the copy with `python3 ../cube-circles-journal/draw/publish_copy.py`, copy `../ideas/IDEAS.md` and `../lit-review/REVIEW.md` into `published/`, republish the same file path with the same `files` map (svgs under `img/ideas/`, the two .md as `text/plain`).

## What is next

1. `MEASUREMENTS.md` (PLAN row 2): baseline already measured — 38 tests, full check passing in three engines.
2. Core: `rng.rs` from the kit, then `layout.rs`, `econ.rs`, tests with `tests/breaks.json` rows, `observer.rs`, `stats.rs`, `view.rs`, `api.rs` (DESIGN.md).
3. Shim `Sim` struct; `web/worker.js`, `web/app.js`, `web/index.html`, `web/style.css`; `data/strings.json`, `data/ui.json`, `GLOSSARY.md` entries; `tests/browser/interactions.py`.
4. `gh repo create sgilson7/cube-circles --public`, enable Pages on gh-pages, `./scripts/publish.sh`, browser check against the live address, *live* journal entry, HANDOFF.

## Files to reopen

- `DESIGN.md` (whole), `PLAN.md` table.
- Template code: `crates/core/src/api.rs` (189 lines: start/act/ui pattern), `crates/shim/src/lib.rs`, `web/app.js`, `web/index.html` (CSP meta), `tests/breaks.json` (form: name, file, find, replace, test), `tests/browser/interactions.py` (`run(page, check, engine)`).
- Page constraints: `crates/core/tests/boundary.rs:94` (forbidden page identifiers), `:411` (shim scan), `:495` (page scan).

## Cards the next session needs

`card:docs.context.how-to-read-builder`, `card:entries.kinds.p2`, `card:kits.readme.the-kits`
