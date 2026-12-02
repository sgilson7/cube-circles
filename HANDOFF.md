# Handoff

Stage 9, written by the agent. `C5 Consolidate in your own words`. A fresh session starts from this file, not from memory.

Commit: 1f267e9 (T9), deployed on Sam's word to https://sgilson7.github.io/cube-circles/ (gh-pages ccda993); before it, 49acc6a (T8, every switch off; T4 was b89ae4a, T3 130460f, T2 51757a7, T1 eeafe53).

## What this is

Cube Circles is a simulated economy built from a friend's group-chat idea: 512 circles of 8 people at the corners of 64 cubes on 8 rings, at the corners of a cube of rings. Each week circles make a product, make required purchases from linked circles, resell optionally and sell to outside customers. The page lets friends watch a seed play, pause, zoom from the cube of rings down to one person, read every transaction of the last half year, rank rings, cubes, circles and people, and see the two claims of the chat measured: the founders' bet against a control without founders, and the outside observer with required purchases on against off. It is published on GitHub Pages from `sgilson7/cube-circles`.

## Rules that hold it up

- Every rule is in `crates/core`; the shim (`Sim`) and the page only forward and draw (`boundary.rs`).
- Chance is keyed (`Rng::keyed(seed, week, entity, purpose)`), so the three runs on one seed draw alike: `the_three_runs_differ_only_where_their_rules_do`, `the_same_seed_gives_the_same_decade_and_another_seed_does_not`.
- Whole-coin money with the ledger identity every week: `the_ledger_identity_holds_every_week`, and on the Results tab for all three runs.
- Decade health: `crates/core/tests/decade.rs` (bounds, no runaway, no freeze, replay), each broken in `tests/breaks.json`.
- Every reader string is in `data/strings.json`; `crates/core/tests/views.rs` draws every screen and fails on a missing key or unfilled placeholder.
- The browser check allows exactly one same-origin worker, `worker.js` (R2.1).

## Shape of the code

| Where | What |
| --- | --- |
| `crates/core/src/layout.rs` | circle numbering, cube edges, rotation, the week's links |
| `crates/core/src/econ.rs` | `Params`, `World::step` (the week, steps 1 to 10), bounds; the T2 rules are the switches `plan_output`, `smooth_price`, `market_rounds` (R2.16); T7's `carry_over`, `delegate`, `release` live in `required_purchase`, `commit`, `delegate_for`, `would_release`, all off by default (R2.28) |
| `crates/core/src/observer.rs` | the observer's rebuild and scores; traceability measures (T4) |
| `crates/core/src/stats.rs` | Gini, shares, kurtosis, autocorrelation, the random-exchange run |
| `crates/core/src/api.rs` | `Session`: three runs, the observer series, every `act` name |
| `crates/core/src/view.rs` | the `Ui`: controls, tabs, map draw lists, panels, charts; `Session::held` and `held_chart` show holdings as shares or coins (T3) |
| `crates/shim/src/lib.rs` | `Sim { new, act }` |
| `web/worker.js`, `web/app.js` | the play loop in the worker; the page draws the `Ui` |
| `data/strings.json`, `data/ui.json` | words; sizes, speeds, rows a page, last week |

## Commands

- `cargo test` (all green), `./scripts/quick-check.sh` while iterating, `./scripts/check.sh` before a publish (`BUILDER CHECK PASSED`).
- `python3 scripts/break_tests.py`: `68 of 68 breaks caught`.
- `cargo test -p tool_core --release --test probe -- --ignored --nocapture`: a decade's numbers for two seeds, for tuning.
- `./scripts/publish.sh`, then `BUILDER_ORIGIN=https://sgilson7.github.io/cube-circles python3 tests/browser/check.py`.

## What will bite within the hour

- `breaks.json` finds exact text: `cargo fmt` or a rename can rot a row; `break_tests.py` says which.
- Playwright's screenshots trip the page's CSP (R2.2); the browser check takes none. `page.wait_for_function` is blocked by the CSP too: wait on `body[data-week=...]`.
- The worker URL carries `app.js`'s `?v=` stamp so a deploy is not served stale.
- The run stops at week 1,040 (`data/ui.json`); history arrays grow with the week.

## The journal

`../cube-circles-journal/`, published privately at https://claude.ai/artifact/6eWz6wS6uhBnDnRRCJ46qp. Newest entries: the *live* entry for T2 and *your fixes* `2026-11-28-money-rules`; republished as version 5 with T3's entries.

## Open for the person

- R2.1: the browser check now allows one worker. Decide whether to keep that change here and whether Builder should carry a worker kit.
- R2.24: under the T4 rules both claims hold, because of rules chosen for that (R2.22): founders 2.50 times their control; with required purchases the observer's best guess is right on 46% of resale money against 75% without. Read whether these are the rules you want the friends to see.
- R2.26 (T5): the searches for the healthiest and the most concentrated economy; report https://claude.ai/artifact/E7jDg6NBWM6WZqaJvs3JiF. The rule-level winners cannot be opened from the page.
- R2.27 (T6): the reconstruction experiment and the paper, outside the project in `../cube-circles-paper/`; report https://claude.ai/artifact/4TChHzfgQPC1oiG4Mtbqd2.
- R2.34 (T8): the audit of the paper's numbers. Every number reproduces. Where the observer's links cannot carry all the money, the old fill places it anyway by breaking the payers' totals (the numbers stand, with that caveat); the greedy fill leaves about 9% unplaced, so its 39.5% is a score and 35.0% is placed right. The extension's results are in `../cube-circles-paper/research/results-summary.md`. Corrected text is in `../cube-circles-paper/research/audit.md`; whether to tell the NetSci organisers is yours to decide.
- R2.31 (T8): the research settings `schedule` and `link_activation` are off by default, merged into `main` (fast-forward) and deployed with the page unchanged.
- R2.30 (T7): release as specified almost never fires and stays off on the page.
- T9 (R2.35 to R2.37): the About tab's Rules panel switches all three runs to rigid commitments with delegation (carry-over, delegation, budget 32,000; `rules=delegation` in the address). The observer counts money off the links as misplaced; under the published rules its readings are unchanged. Read the T9 strings at the foot of `SECOND-ORDER.md`. A delegated payment to another cube is not drawn on the map.
- Rule choices left open for you: pay split equally (R2.5), violations carry no sanction by default (R2.6; T7's `carry_over` is the optional sanction), no zero-intelligence DRI yet (R2.4).

## Mistakes so far

- Drawing: an isometric view put two cube corners on one point (R2.8); now a cabinet view with a test.
- Tests: a bound test that a spoilage break could not fail (R2.14); the break is now unlimited production, and the finding is recorded.
- Tuning: a starting cash that made every chart open with a crash (R2.3).
- Rules: the T1 world was starved, with materials taking 85% of customer money (R2.15); found only when a friend asked after twenty years were run. The headline claims rested on it (R2.17).

## What passed

2026-11-29, T7 (not deployed; the switches are off, so the page is unchanged): `./scripts/check.sh` ended `BROWSER CHECK PASSED in chromium, firefox, webkit` and `BUILDER CHECK PASSED`. `./scripts/count-tests.sh`: 112 passed, 1 ignored. `break_tests.py`: 64 of 64 caught.

2026-11-28, commit b89ae4a (T4): `./scripts/check.sh` ended `BROWSER CHECK PASSED in chromium, firefox, webkit` and `BUILDER CHECK PASSED`; the same browser check against https://sgilson7.github.io/cube-circles passed in three engines (build 8a1bde5c1663). `./scripts/count-tests.sh`: 108 passed, 1 ignored. `break_tests.py`: 60 of 60 caught. More in `MEASUREMENTS.md`.

Tokens (`python3 tools/tokens.py`):

| When | Session | Calls | Context at first plan | Peak | Mean | Compactions | Re-read | Above 200k |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| 2026-11-28 14:46 | a2584090 | 172 | 172k (call 38) | 355k | 226k | 1 | 38.2M | 23% |
| 2026-11-28 21:06 | a2584090 | 230 | 172k (call 38) | 358k | 207k | 2 | 46.7M | 20% |
| 2026-11-28 21:52 | a2584090 | 273 | 172k (call 38) | 358k | 215k | 2 | 57.7M | 20% |
| 2026-11-29 18:51 | a2584090 | 459 | 172k (call 38) | 410k | 232k | 3 | 105.1M | 25% |

## The next action

Read R2.17 and decide whether the group wants a world where the founders' bet and the hiding claim hold; if so, which cash pressure to bring back is the next rule question.

2026-12-01, T8 (branch `research-t8`; both settings off, so the page is unchanged): `./scripts/check.sh` ended `BROWSER CHECK PASSED in chromium, firefox, webkit` and `BUILDER CHECK PASSED` (notes/runs/20261201-105859-check.sh-.log). `./scripts/count-tests.sh`: 116 passed, 1 ignored. `break_tests.py`: 68 of 68 caught.

2026-12-01, T9: `./scripts/check.sh` ended `BROWSER CHECK PASSED in chromium, firefox, webkit` and `BUILDER CHECK PASSED` (notes/runs/20261201-212857-check.sh-.log); `break_tests.py`: 79 of 79 caught. A scripted click-through of the Rules panel in Chromium switched the rules text and the observer's note, kept `rules=delegation` in the address across a reload, and logged no console error. Live: `BUILDER_ORIGIN=https://sgilson7.github.io/cube-circles .venv/bin/python tests/browser/check.py` ended `BROWSER CHECK PASSED in chromium, firefox, webkit`, and the same click-through passed on the live page.

2026-12-01, deploy of 49acc6a (T6 to T8, all switches off) on Sam's word: `./scripts/publish.sh` ran `./scripts/check.sh` to `BROWSER CHECK PASSED in chromium, firefox, webkit` and `BUILDER CHECK PASSED` (notes/runs/20261201-204729-check.sh-.log), pushed gh-pages f75f552; the live check `BUILDER_ORIGIN=https://sgilson7.github.io/cube-circles .venv/bin/python tests/browser/check.py` ended `BROWSER CHECK PASSED in chromium, firefox, webkit`.
