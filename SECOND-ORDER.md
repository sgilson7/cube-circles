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
| R2.1 | divergence | The browser check fails on any worker (`tests/browser/check.py`), and the template has no worker. | The person asked for the simulation to run in a web worker (T1's prompt, "How it's built"). | The check now requires exactly one same-origin worker, `worker.js`, and still fails on any other worker or a service worker. Changing the check is a proposal for Builder too: a kit for a module worker would carry this. | `tests/browser/check.py` | person |
| R2.2 | finding | WebKit's console error "Refused to apply a stylesheet" came from the page. | Playwright injects a style element to hide the caret when it takes a screenshot, and the page's CSP blocks it: one error per screenshot, none without. | Screenshots for the journal pass `caret="initial"`; the browser check takes none. | | done |
| R2.3 | divergence | DESIGN.md left the starting cash open; 20,000 coins a circle was tried first. | The economy settles near 7,000 a circle; starting at 20,000 made every wealth chart open with a crash that the rules do not cause. | Start at 8,000 (`Params::defaults`). The long run is unchanged (probe, seeds 1 and 2). | `crates/core/src/econ.rs` | done |
| R2.4 | divergence | PLAN row 9 promised a zero-intelligence setting for DRIs inside the economy. | The results table needs a random baseline, and the closed random-exchange run (row 14) gives the one the review names. | Built the closed run only (`stats::zero_intelligence`, tested in [0.4, 0.6]). A zero-intelligence DRI setting is left for a later round. | | open |
| R2.5 | divergence | People in a circle would differ in what they hold. | DESIGN.md splits pay equally, so every member of a circle has the same savings; people differ in skill and in their turn as DRI. | Kept as designed. Ranking people ties within a circle. Pay by skill or by turn as DRI would be a rule change for the person. | | open |
| R2.6 | finding | Required purchases would mostly be discharged. | In the long run about 40% are violated each week (seed 1: 653 of 1,688 at week 520): circles short of cash after paying for materials cannot pay. It is the model's main way for a poor circle to stay poor. | Shown on the map, the circle panel and the results table. Whether a violation should carry a sanction is idea 4, a later round. | | open |
| R2.7 | finding | The brief's two claims, measured on the default world (seed "cube", week 120). | Founders with 40% more skill hold about three times the share the same circle holds without them (1.0% against 0.3%; an average circle holds 0.2%). With required purchases the observer places about 45% of optional resale money right; without them, nearly all of it. | Both are measured against controls on the page (Founders and Observer tabs). Both depend on the defaults; the page lets the person change the founders' strength and place. | rule 28 | open |
| R2.8 | divergence | DESIGN.md drew cubes in isometric view. | In isometric view the corner (0,0,0) and the corner (1,1,1) land on the same point, so two rings overlapped. | A cabinet view: depth runs up and to the right (`view::iso`, tested: no two corners together). | `crates/core/src/view.rs` | done |
| R2.9 | divergence | A run could go on for ever. | Each week keeps a row of wealth and prices for every circle in three runs. | A run stops at week 1,040 (twenty years), set in `data/ui.json`; transactions are kept for 26 weeks and people's savings for 52. | `data/ui.json` | done |
| R2.10 | divergence | Opening a ledger would rescore the observer's past. | Scores are kept week by week; only the current week is read again when a ledger opens or closes. | A ledger counts from the week it is opened. | | done |
| R2.11 | divergence | Clippy's range-loop lint would pass on the economy's arrays. | The world is a structure of arrays indexed together by circle, person or cube. | `#![allow(clippy::needless_range_loop)]` in `econ.rs` alone, with the reason in its header. | | done |
| R2.12 | finding | Charts would start at zero. | Wealth and shares move by a few percent once the economy settles, and a zero baseline flattens them. | Charts span the data's own range, padded by a tenth; percentage charts are kept within 0 to 100%. A small move can look large. | | open |
| R2.13 | divergence | Seeds would be numbers. | Friends will type words. | A seed is up to 24 letters, digits or dashes; a number is used as itself and a word is hashed (FNV-1a), so `?seed=pizza` is a world. | `crates/core/src/api.rs` | done |
| R2.14 | finding | Spoilage is what bounds the stock of goods (PLAN row 8, DESIGN.md Bounds). | With spoilage off, and even with prices unable to fall, no circle held more than about 130 units in a decade against a bound of 2,160: required purchases take stock away every week and production is limited by cash. The decade bound test could not be broken by turning spoilage off. | The test's break in `tests/breaks.json` is production unlimited by cash, which it catches. Spoilage stays as a rule (it ages resale stock), but it is not what keeps the economy bounded. | `tests/breaks.json` | done |
| R2.15 | finding | The default world's money would reach the people in it (a friend's reading after twenty years: "too much money is spent on materials and not to the other entities"). | Over years 16 to 20 on 8 seeds, materials took 85% of what customers paid and pay 15%; prices fell from 100 to 57 in 14 weeks and held near 62 against a materials cost near 51; 44% of required purchases failed; customers left half their budget unspent. Report: https://claude.ai/artifact/XTthGcQ3E6XJcKB65r4ob3 | Three rules changed in T2 (R2.16). | | done |
| R2.16 | divergence | DESIGN.md: circles make all their cash covers; prices step only above 90% or below 50% sell-through; money a sold-out offer cannot take is unspent. | Each kept the world starved (R2.15). The person asked for all three to change (T2). | A circle makes last week's units sold plus a fifth, plus 10, less its stock; a price moves by a quarter of the gap from an 80% sell-through, at most 5% a week; customers share leftover money over offers still in stock for 3 more rounds. The numbers are mine. Each rule is a switch in `Params` (`plan_output`, `smooth_price`, `market_rounds`), on by default; with all three off the old world returns (identical twenty-year totals on 8 seeds). | `crates/core/src/econ.rs` tests `a_circle_makes_what_it_expects_to_sell`, `a_price_moves_with_any_sell_through`, `customers_spend_what_a_sold_out_offer_cannot_take`, `units_moved_count_own_product_sold_to_customers_and_circles`; `tests/breaks.json` | done |
| R2.17 | finding | The brief's two claims (R2.7) would survive the rule changes. | Under the T2 rules, 8 seeds, years 16 to 20: the founders' circle holds 0.28% of wealth against 0.16% without founders (an average circle 0.20%), down from 0.78% against 0.15%; the observer places 99.8% of resale money right with required purchases and 97.6% without, so required purchases no longer hide anything. Both effects came from the cash shortage. | Shown as measured on the Founders and Observer tabs; nothing tuned to bring them back. Whether the group wants a world where the claims hold is theirs to say. The founders' numbers here were wrong; corrected in R2.20. | rule 28 | done |
| R2.18 | finding | The three changes would matter about equally. | With only re-routed spending off, the world stays starved (materials 80% of customer money, 19% of required purchases failing). With only planned output off, or only proportional prices off, it stays healthy; with proportional prices off pay is even higher (66% of customer money against 53%), because the proportional rule pulls prices down towards 80% sell-through. | Recorded; all three stay on as asked. | | open |
| R2.19 | divergence | Money on the page would be in coins (T1). | The total is set by the rules' numbers (the customers' budget, the materials cost, the pay and spending rates), so an amount in coins means nothing from world to world. | Holdings (wealth, cash, savings) show as a share of all money in the run by default, with a Coins switch in the controls (T3). Flows (revenue, profit, payments, transactions) stay in coins. The world's own wealth chart stays in coins, since it is all the money. A circle's chart beside its control uses each run's own total. | `crates/core/tests/views.rs` `holdings_show_as_shares_until_coins_are_chosen`; `view.rs` `shares_are_written_to_three_figures`; `tests/breaks.json`; `tests/browser/interactions.py` | done |
| R2.20 | finding | R2.17's founders' numbers (0.28% against 0.16%) were measured right. | My scratch program averaged `World::share_of`, which rounds to whole permille, so 3.2 and 1.9 permille read as 2.8 and 1.6. Measured in millionths over years 16 to 20 on 8 seeds, the founders' circle holds 0.320% of all money against 0.194% for the same circle without founders: 1.65 times, higher on every seed. The page was right all along: it uses `share_of_fine`. | R2.17 and the T2 journal entry said the founders' edge "mostly" vanished; it shrank from about 4.4 times to 1.65 times. Corrected in the journal. Scratch measurements of shares use millionths. | | done |
| R2.21 | finding | The founders' bet, or where a circle sits, would decide who ends up with the money. | Skill decides it. Under the T2 rules (8 seeds, years 16 to 20), circle wealth ranks with its members' average skill at 0.97 (Spearman), 0.99 inside a cube; 98% of the differences between circles are within cubes, 2% between cubes and 0.2% between rings, because every cube's customers spend the same budget. With every person given the same skill, the Gini falls from 0.073 to 0.007 and the founders' circle ends level with its control. How close a product sits to the taste (Spearman −0.73) follows from skill: with equal skill it is −0.08. Founders' strength against their share: +20% skill 1.34 times their control, +40% 1.65, +80% 2.25, +160% 3.06. | Recorded for the person: the founders' bet holds, but only as much as skill buys, and no more than any equally skilled circle gets. | | open |
| R2.22 | divergence | T2's rules were the world the friends would see. | The person asked for the chat's claims "to hold more strongly" (T4). Under T2 the founders held 1.65 times their control and required purchases hid nothing. | Four rules, each a switch in `Params`, all on: customers like quality cubed (`quality_power` 3, the superstar effect, Rosen 1981); skill sets how much a circle can make (`output_by_skill`); each required purchase is a private size from 2 to 18 around 10 (`required_spread` 8, the chat's "a certain amount" and the diagram's "obfuscated volume"); each DRI buys 5 units of the most appealing linked product it does not hold, for visibility, and a better product lends more (`visibility_units`, `visibility_appeal`, the chat's "sell it so that their product can get visibility alongside it"). None favours the founders by construction: every rule applies to every circle. The numbers are mine. | `crates/core/src/econ.rs` tests `customers_feel_quality_more_than_in_proportion`, `skill_sets_how_much_a_circle_can_make`, `a_required_purchase_is_a_private_size_around_the_average`, `a_better_product_lends_more_visibility`, `a_dri_buys_the_best_linked_product_for_visibility`; decade bounds reworked by hand | done |
| R2.23 | finding | Making the founders able to sell more, or pricing required purchases at the seller's own price (CC-Q5 B), would strengthen the founders' bet. | Neither did on its own (8 seeds): skill-set capacity left them at 1.67 times; the seller's price at 1.63. Each cube's customers split a fixed budget in proportion to appeal, so a product 1.5 times as good got about 1.5 times the money. Only customers who prefer quality more than in proportion moved it: power 2 gave 2.10 times, 3 gave 2.50, 4 gave 2.75. At power 3, capacity adds (2.30 without it), private sizes and visibility buys cost the founders a little (2.66 and 2.59 without them). | Power 3 by default; CC-Q5 stays A, with `required_at_posted` as an unused switch. | | done |
| R2.24 | finding | Under T4 the claims hold. | 8 seeds, years 16 to 20: the founders' circle holds 0.447% of all money against 0.186% without founders (2.50 times, at least 2.05 on every seed; an average circle 0.195%). With required purchases the observer places 45.7% of resale money right against 81.2% without; its best guess is right on 46.4% against 75.4% (a guess at random 31.5%); degree of anonymity 68.8% against 53.2%. Under T3 the order was the other way (best guess 54.6% against 45.2%). Gini 0.129; materials 42.5% of customer money; no failed required purchases. | Both claims now hold because of rules chosen to make them hold (R2.22); the page says so on the About tab's rules list. R2.17 closed. | rule 28 | open |
| R2.25 | divergence | Traceability would be the observer's placement score alone (T1). | The person asked for traceability "measured" from papers on deception and untraceability (T4). | A Traceability tab with four measures of resale money, each with and without required purchases: placed right (the existing score), best guess right (Möser et al., PoPETs 2018), the observer's uncertainty in bits (Serjantov and Danezis, PET 2002) and the degree of anonymity (Díaz et al., PET 2002), with a guess at random for scale. Integer logarithms, since the core has no floats. Read as an inference game only (rule 27); no measure or source is about evading real audits. | `crates/core/src/observer.rs` tests `logarithms_and_entropy_worked_by_hand`, `traceability_of_a_hand_made_star`; browser step | done |
| R2.26 | finding | A seed, or a scenario, would make the economy much healthier or much more concentrated (T5). | Searched (evolutionary, about 1,100 worlds a search, 6 years each, winners checked on 8 more seeds over 20 years). Health, defined by me as pay share x (1 - Gini) x (1 - failed share): 0.50 by default; 0.52 at best from page settings; 0.93 with rule settings (a budget of 235,000, materials at 20, customers liking quality in proportion). Concentration, the richest 1% of circles' share: 2.1% by default; 2.8-4.0% from page settings (founders at 3 times the skill, 192 circles); 58-62% with rule settings, all of it the founders' circle, in a world where 90-98% of required purchases fail and members get 5% of customer money. Seeds move health by about 0.005. Putting one setting back at a time: T2's planned production cuts that concentration from 62% to 8%; customers liking quality cubed costs health 0.04; private purchase sizes cost 0.005. | Report for the person; the rule-settings winners cannot be opened from the page, since the address sets only seed, founders, strength and sizes. Scenarios in the address would be a later request. | | open |
| R2.27 | finding | The observer's problem would be new ground (T6). | It is the problem bank supervisors face: estimating who owes whom from each bank's totals (maximum entropy, minimum density). Scratch experiment over the core at b89ae4a, 7 structures x 8 seeds, years 16 to 20: knowing the week's links, maximum entropy places 88.4% of money right; with every link that can exist, 62.8%; with none, 0.8%. Maximum entropy understates payer concentration and a sparse fill overstates it in all seven structures. Commitments: 99.5% discharged, 68.5% of money reciprocated against 23.6% without required purchases. Two of my figures were wrong and corrected in the report: the default world has 512 circles (not 192), and turning off visibility buys moves scores by up to 0.2 points (not none). | Report https://claude.ai/artifact/4TChHzfgQPC1oiG4Mtbqd2; paper and per-sentence figures in `../cube-circles-paper/`, outside the project and never pushed. | | done |
| R2.28 | divergence | Release and delegation could be added to the commitments as they are (T7). | A violation had no consequence beyond being counted, so a release would only have changed the label. | A violated commitment now carries over (`carry_over`): at most one purchase's worth is added to what the buyer owes that seller the next time they are linked. Delegation (`delegate`): the buyer's richest cube neighbour, holding at least twice the amount, buys in its place and takes the goods. Release (`release`): the seller lets the buyer off when the buyer kept its last 4 commitments to it and the seller holds at least 4 times the amount. All three off by default, so the published game is unchanged; `income_max` doubles its required term when carry-over is on. | Tests `a_violated_commitment_carries_over_once`, `a_buyer_that_cannot_pay_delegates_to_the_richest_cube_neighbour`, `a_seller_releases_a_buyer_that_kept_its_last_four_commitments`, `a_kept_commitment_adds_to_the_record`; four rows in `tests/breaks.json` | done |
| R2.29 | finding | Every inter-circle flow runs along a link the observer can see. | A delegated purchase moves money between the delegate and the seller, who need not be linked. The game's own observer (`observer::read`) scores only linked pairs, so it would not see that money at all. | Nothing on the page changes while the switches are off. Putting delegation on the page needs the observer to count money off the links, and glossary entries for release and delegation (the two status strings are listed below). Closed by T9: the observer counts money off the links (R2.35) and the glossary has Carry-over, Delegation and Rigid commitments. | `crates/core/src/observer.rs` (`read`) | done |
| R2.30 | finding | Letting circles release and delegate commitments would make them fail less and change what the observer can infer (T7). | Scratch experiment, 5 rule settings x 5 customer budgets x 8 seeds, years 16 to 20. At budgets of 48,000 and up no commitment fails, so the rules never act. At 32,000: rigid commitments (carry-over only) 34.7% violated, Gini 0.379, maximum entropy 85.1% placed right; with delegation 4.3% violated and 13.8% delegated, Gini 0.334, 16.4% of money off the week's links, 64.7% placed right; release fired on at most 0.4% of commitments and moved violations by under a point. Carry-over alone raised violations over the published rules (20.7% to 34.7%). | Recorded in the paper's T7 section; release as specified is too strict to test the idea, which is a finding about this rule, not about release. | | done |
| R2.31 | divergence | Comparing network structures would need new rules (T8). | The protocol asks for other topologies and for sparser trading with the economy running. The cube edges carry delegation (a delegate is a cube neighbour), so rewiring them would change who may delegate as well as the network. | Two research settings in the core, both off by default: `schedule` (0 the published rotation, 1 contacts frozen at week 0, 2 each cube's contact circle and each ring's contact cube drawn every week; always 844 links) and `link_activation` (the chance, permille, that a scheduled link trades this week; a dropped link has no required or optional purchases). `World::scheduled` keeps the week's links before activation. Rewiring the cube edges stays in the estimator-only benchmark outside the project. Not on the page: the page's own drawing of contacts (`view.rs`) still follows the published rotation, which is right while the settings are off. | Tests `a_frozen_schedule_keeps_week_zeros_contacts`, `a_random_schedule_keeps_the_link_counts_and_replays`, `link_activation_drops_links_and_their_purchases`, `any_contacts_keep_the_link_counts_and_the_published_ones_match_links`; four rows in `tests/breaks.json` | done |
| R2.32 | divergence | Moving the link builder into `Layout::links_with` would leave the break rows untouched. | The row "top links follow the contact cube" named a line the move removed, so `break_tests.py` reported it as rotted (67 of 68). | The row now breaks the same rule at its new place (`let cubes = [self.contact_cube(week); RINGS as usize];`); 68 of 68 caught. | `tests/breaks.json` | done |
| R2.33 | finding | The research settings would leave the published game alone. | With both settings at their defaults, the three historical experiments (reconstruction, commitments, release and delegation) rebuilt against this branch give byte-identical output to the files behind the paper, and a full export of one run matches file for file. | Regression check recorded in `../cube-circles-paper/research/REPRODUCE.md`. | | done |
| R2.34 | finding | The paper's reconstruction scores are the share of money placed right (T6, T7). | Audit in `../cube-circles-paper/research/audit.md`: every number reproduces, but the old maximum-entropy fill never met its own stopping rule in 300 rounds, and when the observer's links cannot carry all the money (fixed links only, or delegation) it places all of it anyway by breaking the payers' totals. Its total still equals the true total, so those scores are the share of money placed right, with the caveat that the estimate contradicts the payer totals (my first draft of this row said they needed relabelling; that was wrong, corrected the same day). The greedy sparse fill leaves about 9% of money unplaced, so its 39.5% is a score and 35.0% is placed right; that one is relabelled. | Corrected text for the person in `../cube-circles-paper/research/audit.md`; the NetSci abstract is left as submitted. | | person |
| R2.35 | divergence | The observer could be left as it was for delegation on the page (T9). | `observer::read` built each circle's totals and the truth from the linked pairs only, so money off the links was in neither: the score would have ignored it. | Each circle's totals and the scores now cover every flow; the observer places money only on the links, and off them only where an opened ledger shows it, so money off the links counts as misplaced. Under the published rules every flow is on a link (`under_the_published_rules_every_flow_runs_along_a_link`, a decade), so the page's readings there are unchanged. The expected required amounts and the traceability measures stay on the links. | Tests `money_off_the_links_counts_as_misplaced`, `an_opened_ledger_shows_its_money_off_the_links`; rows in `tests/breaks.json` | done |
| R2.36 | finding | Turning delegation on in the page's world would show it (T9). | Delegation acts only when a buyer cannot pay. In the default world (budget 64,000) it fired 1 to 4 times in 20 years on each of seeds 101 to 104, of about 1.76 million required purchases (scratch runs with the research exporter). | Sam chose a toggle: the published rules stay the default, and the second rule set is the one where the T7 experiment found delegation acting (R2.30): carry-over and delegation on, each cube's budget 32,000 (`LEAN_BUDGET`). All three runs on the page (main, control, without required purchases) take it, so both claims are still measured against controls under the same rules. | `Params::set_delegation`; tests `the_rule_switch_sets_three_settings_and_puts_them_back`, `the_second_rule_set_moves_money_off_the_links_and_keeps_the_ledger`, `the_rule_set_is_chosen_on_the_page_and_kept_in_the_address` | done |
| R2.37 | divergence | The page would need only the switch (T9). | The rules panel said a circle that cannot pay breaks the commitment, the week's counts had no delegated column, and the cube map drew money only on its edges. | Under rigid commitments the rules panel shows `rule.4.delegation`, the week's counts add the delegated ones, the observer's note adds how money off the links scores, and the cube map draws a delegated payment between two corners that share no edge as a dotted line with its own tip. A delegated payment to another cube is not drawn on the map; it shows in the transactions and the observer's table. | Test `the_second_rule_set_shows_on_the_map_and_in_the_words`; every screen drawn under both rule sets (`every_screen_draws_with_every_string_filled`) | done |

## Strings written by the agent

Each reader-visible string the agent wrote, with its key, for the person to read.

| Key | String |
| --- | --- |
| `title` | Cube Circles |
| `intro` | Cube Circles is a simulated economy built from a friend's group-chat idea. Small circles of people make a product and sell it. Every circle sits at a corner of a cube, every cube on a ring, and eight rings at the corners of the cube of rings. Each week every circle must buy from the circles it is linked to, may buy more to resell, and sells to outside customers, who are where the money comes from. |
| `about.how` | Press Play and watch the weeks go by, or Pause and look around. Click any ring, cube, circle or person on the map to look closer. The tabs show the rankings, every transaction of the last half year, the founders' bet, the outside observer's game and how the run compares with what economists find in real economies. |
| `about.credit` | The idea is a friend's group-chat idea. Everything here is a simulation: the circles, people, products and customers are made up, and nothing here is advice about real money. |
| `about.share` | A world comes from its seed. The address bar holds the seed, so sending the address shows your friends the same world, week by week. |
| `about.size` | This world has {people} people in a circle and {cubes} cubes on a ring: {circles} circles and {persons} people. Changing a size starts a new world on the same seed and runs it to the same week. The first row of buttons sets people in a circle, the second cubes on a ring. |
| `panel.about` | About |
| `panel.rules` | One week, in order |
| `panel.size` | World size |
| `rule.1` | Turns move on. Each circle's DRI is the next member; each cube's contact circle and each ring's contact cube move on by one. |
| `rule.2` | Circles make about what they sold last week, with a little to spare, less what is still on the shelf, and no more than their cash pays for. Skilled circles make it cheaper and can make more. |
| `rule.3` | Each cube's reference price is set: the middle of its circles' prices. |
| `rule.4` | Required purchases: across every link, each circle buys from the other at the seller's cube's reference price. The amount changes each week around a set average, and only the two circles know it. A circle that cannot pay breaks the commitment; a seller with too little stock sells what it has. |
| `rule.5` | Optional resale: each DRI buys more from a linked circle when reselling it should pay, and a little of the best product it is linked to, to sell beside its own for visibility. |
| `rule.6` | Outside customers spend each cube's weekly budget, much more on better products and those close to their taste, more on circles that resell good products, and more on lower prices. Money meant for a circle that sells out goes to circles that still have stock. |
| `rule.7` | A share of unsold goods spoils. |
| `rule.8` | Each circle pays its members a share of its cash; people spend a share of their savings. |
| `rule.9` | The customers' taste drifts, each DRI moves the product towards the taste as they see it, and sets next week's price from how much sold: up when more sold than the target, down when less, and further the further it is. |
| `week.none` | Before the first week |
| `week.label` | Week {n} · year {year}, week {week} |
| `status.playing` | Playing, {n} weeks a second |
| `status.paused` | Paused |
| `control.play` | Play |
| `control.pause` | Pause |
| `control.step` | Step a week |
| `control.speed` | {n} a second |
| `control.newseed` | New world |
| `field.jump` | Go to week |
| `field.jump.go` | Go |
| `field.seed` | Seed |
| `field.seed.go` | Start this world |
| `msg.end` | This run has reached its last week. Start a new world or go back to an earlier week. |
| `msg.ledgers.full` | The observer has opened as many ledgers as it may. Close one first. |
| `msg.size` | A size must be between three and twelve. |
| `tab.look` | Map |
| `tab.rank` | Rankings |
| `tab.tx` | Transactions |
| `tab.founders` | Founders |
| `tab.observer` | Observer |
| `tab.results` | Results |
| `tab.about` | About |
| `name.world` | Cube of rings |
| `name.ring` | Ring {ring} |
| `name.cube` | Cube {ring}-{cube} |
| `name.circle` | Circle {ring}-{cube}-{corner} |
| `name.person` | Person {ring}-{cube}-{corner}-{member} |
| `name.members` | Members of {circle} |
| `name.outside` | Outside customers |
| `name.suppliers` | Materials |
| `name.spending` | Spending |
| `name.founders` | {name} (founders) |
| `tier.1` | Top fifth |
| `tier.2` | Second fifth |
| `tier.3` | Middle fifth |
| `tier.4` | Fourth fifth |
| `tier.5` | Bottom fifth |
| `tier.short` | T{n} |
| `map.world` | The cube of rings. Each ring is a large disc at a corner, its cubes the small dots round it. The number in a dot is its tier, from one (richest fifth) to five. Ringed dots are this week's contact cubes. Lines are the edges of the cube of rings. |
| `map.ring` | {ring}: its cubes, each a small cube of circles. Thick lines are this week's ring links between contact circles. |
| `map.cube` | {cube}: eight circles at its corners. Numbers on edges are the money that crossed the edge this week, both ways together. |
| `map.circle` | {circle}: its members round the circle. The square is this week's DRI. |
| `map.person` | {person}: savings over the weeks kept for each person. |
| `map.contactcube` | contact cube |
| `map.toplink` | links to other rings |
| `map.dri` | DRI |
| `map.member` | Member {n} |
| `map.price` | price {n} |
| `map.stock` | stock {n} |
| `tip.toplink` | An edge of the cube of rings: the two rings' contact circles buy from each other this week. |
| `tip.ringlink` | A ring link: neighbouring cubes' contact circles buy from each other this week. |
| `tip.edge` | {a} paid {b} {ab}; {b} paid {a} {ba} this week. |
| `guide.world` | Each ring, cube and circle carries its tier: one for the richest fifth of its level, five for the poorest. Click a ring, a cube's dot or a row of the table to look closer. |
| `panel.week` | This week |
| `kv.money` | Money held by everyone |
| `kv.gini` | Gini |
| `kv.outside` | Paid by outside customers |
| `kv.production` | Spent on materials |
| `kv.consumption` | Spent by people |
| `kv.required` | Required purchases |
| `kv.required.value` | {done} discharged, {short} short, {violated} violated |
| `kv.optional` | Optional resale |
| `kv.optional.value` | {n} purchases, {money} coins |
| `kv.priceschanged` | Circles that changed price |
| `kv.ledger` | Every coin accounted for |
| `panel.rings` | Rings by wealth |
| `panel.cubes` | Cubes by wealth |
| `panel.circles` | Circles by wealth |
| `panel.wealthchart` | Wealth over time |
| `chart.wealth` | Wealth |
| `chart.week` | week {n} |
| `chart.thisrun` | This run |
| `chart.control` | Same seed, no founders |
| `chart.average` | An average circle |
| `chart.savings` | Savings |
| `kv.tier` | Tier |
| `kv.rank` | Rank by wealth |
| `kv.rank.value` | {n} of {of} |
| `kv.wealth` | Wealth |
| `kv.revenue4` | Revenue, last four weeks |
| `kv.profit4` | Profit, last four weeks |
| `kv.growth13` | Growth, last thirteen weeks |
| `kv.contactcube` | Contact cube |
| `kv.contactcircle` | Contact circle |
| `kv.mainproduct` | Main product |
| `kv.taste` | Customers' taste |
| `kv.reference` | Reference price |
| `kv.budget` | Outside customers this week |
| `kv.budget.value` | {spent} of {budget} spent |
| `kv.founders` | Founders' circle |
| `kv.dri` | DRI this week |
| `kv.cash` | Cash |
| `kv.savings` | Members' savings |
| `kv.price` | Price |
| `kv.cost` | Cost to make a unit |
| `kv.own` | Own product in stock |
| `kv.resale` | Resale stock |
| `kv.resale.value` | {units} units from {sources} circles |
| `kv.quality` | Quality |
| `kv.variant` | Variant |
| `kv.variant.value` | {v}, {d} from the customers' taste |
| `kv.appeal` | Appeal to customers |
| `kv.visibility` | Visibility |
| `kv.sellthrough` | Sell-through |
| `kv.revenue1` | Revenue this week |
| `kv.profit1` | Profit this week |
| `kv.circle` | Circle |
| `kv.skill` | Skill |
| `kv.personsavings` | Savings |
| `kv.pay` | Pay this week |
| `kv.nextdri` | Turn as DRI |
| `kv.founder` | A founder |
| `dri.next` | in {n} weeks |
| `dri.next.now` | next week |
| `yes` | Yes |
| `no` | No |
| `none` | None yet |
| `role.member` | Member |
| `action.ledger.open` | Open this ledger to the observer |
| `action.ledger.close` | Close this ledger |
| `action.ledger.closeone` | Close the ledger of {circle} |
| `action.founders.here` | Make this the founders' circle |
| `action.founders.look` | Look at the founders' circle |
| `action.tx` | Show this circle's transactions |
| `action.backtocircle` | Back to the circle |
| `action.observer.pick` | Pick a circle to open |
| `panel.members` | Members |
| `panel.commitments` | This week's required purchases |
| `panel.lots` | Resale stock by source |
| `note.commitments` | Click a row to look at the other circle. |
| `col.rank` | Rank |
| `col.name` | Name |
| `col.tier` | Tier |
| `col.wealth` | Wealth |
| `col.revenue` | Revenue, four weeks |
| `col.profit` | Profit, four weeks |
| `col.growth` | Growth, thirteen weeks |
| `col.role` | Role |
| `col.skill` | Skill |
| `col.savings` | Savings |
| `col.pay` | Pay this week |
| `col.buyer` | Buyer |
| `col.seller` | Seller |
| `col.units` | Units |
| `col.price` | Price |
| `col.status` | Status |
| `col.source` | Made by |
| `col.week` | Week |
| `col.kind` | Kind |
| `col.from` | From |
| `col.to` | To |
| `col.amount` | Coins |
| `col.note` | Note |
| `col.when` | When |
| `col.thisrun` | This run |
| `col.control` | Same seed, no founders |
| `col.average` | An average circle |
| `col.ratio` | This run against no founders |
| `col.run` | Run |
| `col.thisweek` | All money, this week |
| `col.year` | All money, last year |
| `col.optthisweek` | Optional resale, this week |
| `col.optyear` | Optional resale, last year |
| `col.estimate` | Observer's estimate |
| `col.truth` | True flow |
| `col.error` | Misplaced |
| `col.measure` | Measure |
| `col.unrequired` | Same seed, no required purchases |
| `col.zi` | Random exchange |
| `col.review` | What studies of real economies find |
| `status.discharged` | Discharged |
| `status.short` | Short |
| `status.violated` | Violated |
| `status.released` | Released |
| `status.delegated` | Delegated |
| `status.plain` | Done |
| `panel.rank` | Rankings |
| `guide.rank` | Choose what to rank and by what. Click a row to look at it on the map. |
| `rank.level.rings` | Rings |
| `rank.level.cubes` | Cubes |
| `rank.level.circles` | Circles |
| `rank.level.people` | People |
| `rank.metric.wealth` | Wealth |
| `rank.metric.revenue` | Revenue, four weeks |
| `rank.metric.profit` | Profit, four weeks |
| `rank.metric.growth` | Growth, thirteen weeks |
| `rank.person.wealth` | Savings |
| `rank.person.revenue` | Pay this week |
| `rank.person.profit` | Savings |
| `rank.person.growth` | Growth of savings, thirteen weeks |
| `note.rank.people` | People hold savings, not revenue: revenue ranks them by this week's pay, profit by savings. |
| `pager.prev` | Previous |
| `pager.next` | Next |
| `pager.page` | Page {n} of {of} |
| `panel.tx` | Transactions |
| `guide.tx` | Every movement of money in the last half year of the main run, newest first. Choose a kind, this week or the whole half year, and, after picking a place on the map, only that place's transactions. Click a row to look at the circle. |
| `tx.kind.all` | All kinds |
| `kind.required` | Required purchase |
| `kind.optional` | Optional resale |
| `kind.outside` | Outside sale |
| `kind.production` | Materials |
| `kind.pay` | Pay |
| `kind.consumption` | Spending |
| `tx.weeks.last` | This week |
| `tx.weeks.all` | Last half year |
| `tx.focus.off` | Everywhere |
| `tx.focus.on` | Only {place} |
| `tx.product` | made by {circle} |
| `note.tx` | {n} transactions, {money} coins. |
| `panel.founders` | The founders' bet |
| `guide.founders` | The chat's claim is that the founders get rich. Here one circle's members are more skilled than average by the strength below: they make their product cheaper and better and judge prices and taste better. The same seed is run beside it with that circle's members at their ordinary skill, so the difference is the founders' advantage and nothing else. |
| `guide.founders.move` | To move the founders, look at any circle on the map and choose to make it the founders' circle. Both runs restart from the first week and catch up to this week. |
| `kv.founderscircle` | Founders' circle |
| `kv.strength` | Founders' extra skill |
| `founders.strength` | {n} more skill |
| `panel.founders.share` | The founders' share of all wealth |
| `founders.year` | End of year {n} |
| `founders.now` | Now |
| `note.founders` | An average circle holds one part in the number of circles. The last column is how many times richer the founders' circle is than the same circle without founders. |
| `panel.founders.chart` | The founders' share of all wealth, week by week |
| `panel.observer` | The outside observer |
| `guide.observer` | The chat's second claim is that required purchases hide the flows of money. The outside observer sees how much each circle paid to other circles and received from them each week, and which circles were linked, but not who paid whom. It guesses each link's flow by sharing each circle's payments among its partners in proportion to what they received. |
| `guide.observer.score` | Its score is the share of money it placed on the right link: one hundred percent is every coin right. It is scored on all money, and on optional resale alone after taking off what the rules say required purchases should be. The same seed is run without required purchases, and both scores are shown for both runs. |
| `guide.observer.game` | This is a game about what can be worked out from totals on a network. It is not a model of any real way of hiding money. You may open up to three circles' ledgers to the observer from the map; it then knows their links exactly. |
| `kv.opened` | Ledgers opened |
| `panel.observer.scores` | How much the observer placed right |
| `run.required` | With required purchases |
| `run.unrequired` | Without required purchases |
| `note.observer` | Higher is easier to see. If required purchases hide the flows, the first row's optional score is lower than the second row's. |
| `panel.observer.chart` | Optional resale placed right, week by week |
| `panel.observer.worst` | This week's worst guesses |
| `panel.results` | Results |
| `guide.results` | How this run compares with the patterns economists find in real economies, beside the same seed without founders, the same seed without required purchases, and a random exchange run in which linked circles pool their cash and split it at random each week, with nothing entering or leaving. |
| `panel.facts` | Measures at this week |
| `fact.gini` | Gini of circles' wealth |
| `fact.gini.ref` | Random exchange gives about one half; real wealth is often higher |
| `fact.top1` | Share of the richest hundredth of circles |
| `fact.top1.ref` | Wealth piles up at the top in real economies |
| `fact.top10` | Share of the richest tenth of circles |
| `fact.top10.ref` | Often around half or more of all wealth |
| `fact.poorer` | Circles poorer than a year ago |
| `fact.poorer.ref` | Many are, even in a growing economy |
| `fact.required` | Required purchases' share of money between circles |
| `fact.required.ref` | No real comparison: a rule of this game |
| `fact.violated` | Required purchases violated, last year |
| `fact.violated.ref` | No real comparison: a rule of this game |
| `fact.kurtosis` | Fat tails of price changes (excess kurtosis) |
| `fact.kurtosis.ref` | Above zero: big jumps are more common than a bell curve says |
| `fact.autocorrelation` | Price changes following the last change (autocorrelation) |
| `fact.autocorrelation.ref` | Near zero or a little below |
| `note.facts` | Gini runs from zero (all equal) to one (one circle holds everything). Price measures use the last year of every circle's price. |
| `panel.health` | Health of the run |
| `health.ledger` | Every coin accounted for, all three runs |
| `health.cash` | Largest cash against its bound |
| `health.savings` | Largest savings against its bound |
| `health.stock` | Largest stock against its bound |
| `health.prices` | Price changes in the last quarter |
| `health.prices.value` | {n} in {weeks} weeks |
| `health.trade` | Units sold to outside customers this week |
| `health.of` | {a} of {b} |
| `note.lots.none` | None held at the end of this week: outside customers bought it or it spoiled. |
| `control.shares` | Shares |
| `control.coins` | Coins |
| `about.shares` | Wealth, cash and savings show as a share of all money in the run. The total itself comes from the rules' numbers, such as the customers' budget, so shares are what to compare; choose Coins to see the amounts. Revenue, profit and payments stay in coins. |
| `tab.trace` | Traceability |
| `panel.trace` | How traceable is the resale money? |
| `guide.trace` | The chat's claim is that required purchases make the money impossible to follow. This tab measures how well the outside observer can tell where each circle's optional resale money went, from the totals it sees, in this run and in the same seed without required purchases. |
| `guide.trace.measures` | Four measures from research on anonymity and on tracing payments. Placed right: the share of resale money the observer puts on the right link. Best guess right: name one seller for each buyer, and count the resale money that went to it, as Möser and colleagues scored guesses on Monero payments. Uncertainty: how spread out the observer's estimate is, in bits, the effective anonymity set of Serjantov and Danezis. Degree of anonymity: that uncertainty as a share of the most possible, as Díaz and colleagues define it. |
| `guide.trace.game` | This is a game about what can be worked out from totals on a network. It is not a model of any real way of hiding money. Uncertainty measures how unsure the observer is, not whether it is wrong: an observer can be sure and wrong. |
| `panel.trace.table` | Traceability over the last year |
| `trace.placed` | Resale money placed on the right link |
| `trace.guess` | Best guess right |
| `trace.chance` | A guess at random would be right |
| `trace.uncertainty` | Observer's uncertainty |
| `trace.anonymity` | Degree of anonymity |
| `trace.bits` | {bits} of {max} bits |
| `note.trace` | Means of each week over the last year. Lower placed-right and best-guess figures and higher uncertainty mean the money is harder to follow. Opening ledgers on the Observer tab shows those circles' links to the observer and changes these figures from that week on. |
| `panel.ruleset` | Rules |
| `about.ruleset` | The published rules are the default. Rigid commitments are a second set from the research: a violated commitment carries over, a buyer that cannot pay can pass the purchase on by delegation, and each cube's customers spend {lean_budget} coins a week. Changing the rules starts a new world on the same seed and runs it to the same week. |
| `rules.published` | Published rules |
| `rules.delegation` | Rigid commitments with delegation |
| `rule.4.delegation` | Required purchases: across every link, each circle buys from the other at the seller's cube's reference price. The amount changes each week around a set average, and only the two circles know it. A circle that cannot pay passes the purchase to its richest cube partner by delegation, if one can afford it; otherwise it breaks the commitment, and the units carry over to the next time the two are linked. A seller with too little stock sells what it has. |
| `kv.required.value.delegation` | {done} discharged, {delegated} delegated, {short} short, {violated} violated |
| `msg.rules` | Choose the published rules or rigid commitments with delegation. |
| `tip.offlink` | {a} paid {b} {ab} this week off the links: a delegated purchase. |
| `note.observer.offlink` | Under rigid commitments some money moves off the links by delegation. The observer knows only the links, so that money counts as misplaced unless an opened ledger shows it. |
| glossary `Carry-over` | Under rigid commitments, the units of a violated commitment are added to what the buyer owes that seller the next time the two are linked, up to one purchase's worth. |
| glossary `Delegation` | Under rigid commitments, a buyer that cannot pay a required purchase passes it to the richest of its cube partners holding at least {delegate_margin} times the price. That circle pays the seller and takes the goods. The two need not be linked, so the money can move off the week's links. |
| glossary `Rigid commitments` | The page's second set of rules, from the research: violated commitments carry over, a buyer that cannot pay can use delegation, and each cube's customers spend {lean_budget} coins a week. |
| glossary `Commitment` (added sentence) | Under rigid commitments it can also end delegated. |
