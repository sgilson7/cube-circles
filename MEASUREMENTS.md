# Measurements

Stage 4, recorded by the agent before building and again at handoff. `B2 Require step-by-step justification`.

The state measured rather than recalled, so later changes can be compared with it. A probe prints numbers and asserts loose bounds at most; record its output here with the command that produced it.

| What | Command | Result | When |
| --- | --- | --- | --- |
| Toolchain | `rustc --version; wasm-bindgen --version` | rustc 1.99.0, wasm-bindgen 0.2.127 | 2026-11-28 |
| Core tests, baseline | `./scripts/count-tests.sh` | 38 (template) | 2026-11-28, 24a889b |
| Full check, baseline | `./scripts/check.sh` | passed in three engines after Playwright was installed (R1.2) | 2026-11-28 |
| Core tests, first build | `cargo test` | 95 run, all passed (66 unit, 15 boundary, 6 copy, 4 decade, 2 views, 2 no-storage) plus the ignored probe | 2026-11-28 |
| WebAssembly size | printed by `./scripts/build.sh` | 578 KB | 2026-11-28 |
| Breaks caught | `python3 scripts/break_tests.py` | 45 of 45, after reworking two (R2.14 and the last-week test) | 2026-11-28 |
| A decade, three runs | `cargo test` timing of `views.rs` (debug, 1,040 weeks x 3 runs) | 3.8 s in a debug build; the page replays a jump in the release WebAssembly | 2026-11-28 |
| Long-run economy | the probe, seeds 1 and 2, week 520 | about 2.04 million coins in and 1.72 million to materials a week; circle wealth 3,400 to 37,000, median 7,300; prices 50 to 78; about 650 of 1,688 required purchases violated a week; largest stock 83 against a bound of 2,160 | 2026-11-28 |
| Founders and observer | the page, seed "cube", week 120 | founders' share 1.01% against 0.33% for the same circle without founders (average 0.20%); observer's optional-resale score about 45% with required purchases, about 98% without | 2026-11-28 |
| Where the money goes, T1 rules | scratch program over `tool_core`, seeds cube, pizza, 1 to 6, years 16 to 20 of 20 | materials 85% of customer money, pay 15%; 2.04 million of 4.10 million budget spent a week; median price 62; 44% of required purchases failed; Gini 0.32; founders 0.78% against 0.15%; observer 53% against 96% | 2026-11-28 |
| Where the money goes, T2 rules | the same program and seeds | materials 47%, pay 53%; 4.07 million spent a week; median price 112; no failed required purchases; Gini 0.07; founders 0.28% against 0.16%; observer 99.8% against 97.6% | 2026-11-28 |
| Breaks caught, T2 | `python3 scripts/break_tests.py` | 49 of 49, after two rows were pointed at rewritten lines | 2026-11-28 |
| Why total money levels off, T2 rules | scratch program over `tool_core`, 8 seeds (default) and 3 seeds (variants), years 16 to 20 | 38.70 million held against 18 x (customer money - materials) = 38.74 million; the same level from 0.5, 4.1, 25.6 and 102 million at the start; none from 0; within 5% by week 35 | 2026-11-28 |
| Who ends up with the money, T2 rules | the same, per circle, money in millionths | wealth against skill: Spearman 0.97 (0.99 inside a cube); 98% of variance within cubes; equal skill gives Gini 0.007 against 0.073; founders 0.320% against 0.194% for their control (R2.20, R2.21) | 2026-11-28 |
| Breaks caught, T3 | `python3 scripts/break_tests.py` | 52 of 52 | 2026-11-28 |
| The claims under T4 rules | scratch programs over `tool_core`, 8 seeds, years 16 to 20 | founders 0.447% against 0.186% (2.50 times, at least 2.05); resale best guess 46.4% with required purchases against 75.4% without (chance 31.5%); placed right 45.7% against 81.2%; degree of anonymity 68.8% against 53.2%; Gini 0.129; materials 42.5% | 2026-11-28 |
| Breaks caught, T4 | `python3 scripts/break_tests.py` | 60 of 60, after two rows were pointed at rewritten lines | 2026-11-28 |
| Searches for health and concentration (T5) | scratch search over `tool_core` at b89ae4a, 9 seeds for each winner, 20 years | health 0.50 default, 0.51-0.52 page settings, 0.93 rule settings; richest 1% share 2.1% default, 2.8-4.0% page settings, 58-62% rule settings (R2.26) | 2026-11-28 |

## Not measured

Devices, browsers and conditions no measurement here covers.
