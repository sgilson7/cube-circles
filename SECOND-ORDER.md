# Second-order notebook

Stage 6, kept by the agent as the work happens, not afterwards. `B3 Build in self-questioning`.

The code and tests are the work; this file is the record about the work. It is where a decision the agent made alone, an assumption that turned out wrong, or something only the person can do becomes visible to the person. With the plan approved in advance, it is the main place those decisions surface before the person uses the tool. [`docs/procedure.md`](https://github.com/sgilson7/builder-setting/blob/main/docs/procedure.md#the-second-order-notebook) says why.

One row per assumption, surprise or open item. **Kind** is *divergence* (what was assumed, what turned out to be true, what changed), *finding*, or *worklist* (the person's to do). Number rows by round (R1.1, R1.2, then R2.1 after the first triage) so a later round does not renumber an earlier one. **Rule** is the rule the row produced for later sessions, and where it now lives (`CLAUDE.md`, a test, `tests/breaks.json`), or blank. **Status** is *done*, *open*, or *person*; every *person* row is named in `HANDOFF.md`. `scripts/notebook_check.py` checks the form of each row and that the notebook is not empty once `PLAN.md` holds a decision, not what the rows say.

| # | Kind | Assumed or found | What is true | What changed | Rule | Status |
| --- | --- | --- | --- | --- | --- | --- |
| R1.1 | divergence | The opening prompt approves the plan in advance, so stage 3 could be skipped. | The same prompt asks me to write `PLAN.md` and stop until the journal's questions are answered. | I stop after the opening entry and `PLAN.md` this round; the advance approval applies from the next round on. BRIEF.md's Autonomy paragraph says both. | BRIEF.md, Autonomy | done |
| R1.2 | finding | `./scripts/check.sh` would run on the untouched copy. | Steps 1 to 8 passed with 38 tests; step 9 failed: `No module named 'playwright'`. `./scripts/setup.sh` installed Playwright 1.63.0 and three engines into `.venv/`. | Playwright installed before any build step; `./scripts/check.sh` then passed in full, three engines. The baseline goes in `MEASUREMENTS.md` at stage 4. | | done |
| R1.3 | finding | Playwright's Chromium could take a screenshot of a local SVG file. | `page.screenshot` timed out after 30 s in Chromium (fonts loaded, then nothing); WebKit took the same shot at once. Seen while drawing the journal's pictures, not in the browser check. | Journal screenshots use WebKit. If the browser check stalls in Chromium, look here first. | | open |
| R1.4 | divergence | The review's §1.2 recommends one web worker per ring, with messages only on links between rings. | The cube of rings is 512 circles stepped once a week, which needs no parallelism by the review's own estimate (§1.1). | One worker runs the whole simulation; split by ring only if a measurement shows a week takes too long. Noted in the opening entry. | PLAN.md row 15 | open |
| R1.5 | divergence | The review's §1.7 suggests checkpoints in IndexedDB for a run that lasts weeks. | Builder's default build keeps no browser storage (D17). | No storage: a run is rebuilt from its seed and week. CC-Q4 lets the person choose a shared or persistent world instead. | | open |
| R1.6 | finding | The chat's last line could be read whole. | Its end is hidden behind the app's name labels; "[get visibility alongside it]" is a reading in `refs/BRIEF.md`. | The visibility rule (CC-6) rests on that reading and is flagged as the rule most open to correction. | journal CC-6 | open |
| R1.7 | finding | The journal stays on disk; BRIEF.md grants only the GitHub repository and Pages. | The person asked in the session for the journal as an artifact. | Published privately at https://claude.ai/artifact/6eWz6wS6uhBnDnRRCJ46qp with the `db` capability, so the answer chips save there; `../cube-circles-journal/draw/publish_copy.py` makes the copy. Republish after every entry. | journal README | done |

## Strings written by the agent

Each reader-visible string the agent wrote, with its key, for the person to read.

| Key | String |
| --- | --- |
