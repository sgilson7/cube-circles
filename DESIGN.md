# Design for the first build (T1)

How PLAN.md rows 3 to 15 are built. Decisions made here alone are also rows in `SECOND-ORDER.md` once built. Numbers are defaults in `Params`, set through `act`.

## Shape

- `crates/core/src/`: `rng.rs` (copied from `../builder/kits/realtime/crates/core/src/rng.rs` with its tests), `layout.rs`, `econ.rs`, `observer.rs`, `stats.rs`, `view.rs`, `api.rs`. No floats, no HashMap, no identifier named `time` (banned by `boundary.rs`).
- Chance: every draw comes from `rng::mix(seed, week, entity, purpose)` (SplitMix64 of a combined key), never from a shared stream, so the founders' run, the control and the no-required run consume identical draws and differ only where their rules differ.
- Shim: a `#[wasm_bindgen] struct Sim(tool_core::api::Session)` with methods that each make one core call (`new`, `act(name, value) -> String`). No branch, loop or `?`.
- Page: `web/index.html`, `web/app.js` (draws), `web/worker.js` (module worker: `new Worker("worker.js", {type: "module"})`, imports `./pkg/tool_shim.js`, holds the Sim, runs the play loop with `setInterval` at the ms the core's view gives). No `importScripts`, `Math`, `Number`, `parseInt`, numeric literals other than 0 and 1. Strings in `data/strings.json`; presentation numbers in `data/ui.json`.
- URL: `?seed=…` read by the page as a string and passed to `act("url.read", search)`; the core parses it and gives a default seed (so a shared link shows the same world). The core returns the query string for `history.replaceState`.

## Layout (CC-Q2 A)

- Circle id = ((ring × cubes_per_ring) + cube) × 8 + corner; person id = circle × people + member. Default 8 rings × 8 cubes × 8 circles = 512 circles, 4,096 people.
- Corners (x, y, z) ∈ {0,1}³, corner = x + 2y + 4z; cube edges join corners differing in one bit: 12.
- Rotation (CC-Q6 A): DRI member = week mod people; each cube's contact circle = corner (week mod 8); each ring's contact cube = week mod cubes_per_ring.
- Links each week: 768 cube edges; ring links cube i ↔ i+1 (mod n) between the two cubes' contact circles (64); top links on the 12 edges of the cube of rings between the rings' contact cubes' contact circles (12). Total 844; 1,688 required purchases a week.

## The week (econ.rs, `World::step`)

1. Rotate. 2. Produce: up to Y = 80 units at cost = base_cost (50) × 1000 / circle skill (permille), paid out (sink: production cost); produce only what cash covers. Since T2 (R2.16), also no more than last week's own units sold × 1.2 + 10 − stock held. 3. Reference price per cube = lower median of last week's 8 posted prices. 4. Required purchases: each link both ways, q = 10 units at the seller's cube's reference price; a commitment keyed (week, buyer, seller); discharged, or violated (buyer short of cash) or short (seller short of stock), recorded. 5. Optional resale: the DRI buys up to 10 more of a neighbour's product when expected margin = my_price × my_sell_through × appeal_b / appeal_mine − their_price > 0, spending at most 20% of cash. 6. Outside customers: each cube's budget B = 64,000 per week shared over offers (own stock and resale stock of each circle at its price) by weight = appeal × visibility / price, largest-remainder rounding; units = min(stock, spend / price); since T2, what sold-out offers could not take is shared again over offers with stock, up to 3 more rounds; what is left never enters. Appeal = quality × (300 + 700 × max(0, R − |variant − taste|) / R) / 1000. Visibility = 1000 + 150 per distinct resold source in stock (up to 3) (CC-6). 7. Spoilage 10% of each stock. 8. Pay 10% of cash split over members; people consume 10% of savings (sink: consumption). 9. Taste drift ±20 per week per cube (seeded), kept within ±band of the cube's main product; the DRI nudges the variant toward taste by an amount set by skill. 10. Price rule for next week: since T2, move by (sell-through − 80%) × 250 / 1000, within ±5%, at least a coin (before T2: sell-through ≥ 90% → +5%, < 50% → −5%, else hold); plus a seeded slip of up to ±(3% × (1400 − skill) / 800); clamped to [cost, 4 × 100].
- Founders: one circle (default circle 0) whose members' skill is raised by the founders' strength (default +40%); the control run uses the same seed with the raise off.
- Records: transactions for the last 26 weeks (main run only): week, kind (required, optional, outside sale, production cost, pay, consumption), from, to, units, amount, status. Per-circle money history for the whole run (for sparklines and rankings).

## Bounds (CC-14)

- Circle cash after pay ≤ 9 × I_max, I_max = B + 8 links × (q + 10) × price_max. Person savings ≤ 9 × (cash bound / 10 / 8). Stock ≤ 9 × (Y + 8 × 20). The core states these (`bounds()`); tests check them with numbers worked by hand.

## Observer (CC-10)

- Sees each circle's weekly totals paid to and received from other circles, and the public link structure. Rebuilds each directed link's flow as paid_a × received_b / Σ received over a's partners that week. Opened ledgers (up to 3 a week, chosen by the visitor or none) give exact flows on that circle's links; the rest is reallocated. Score (permille) = 1000 − 500 × Σ|estimate − true| / Σ true. Reported for the main run and for the same seed with required purchases off.

## Results (row 14)

- Test: zero-intelligence closed run (random exchanges on the links, no sources, no sinks), circle-cash Gini in [400, 600] permille at week 520.
- Reports: Gini, top 1% and 10% shares, share of circles poorer than a year ago, required purchases as a share of inter-circle sales, posted-price change kurtosis and lag-1 autocorrelation, founders' share against the control at years 1, 5, 10.

## Views (view.rs)

- Levels: world (cube of rings) → ring → cube → circle → person, with a breadcrumb. A draw list of integer-coordinate shapes (line, circle, rect, poly, text) each with a class and an optional action; tiers (quintiles by money held) carried by a class and a text label, never colour alone.
- Panels: kv tables, ranked tables (rings, cubes, circles, people by money held, revenue or profit over 4 weeks, growth over 13 weeks), transactions (filter by entity and kind, paged), commitments, sparkline bars, founders and observer and results panels. Every row can carry an action (inspect, set founders, open ledger).
- Controls: play, pause, step, speed (1, 4, 16, 52 weeks a second, as weeks per tick and ms per tick), jump to week (replays from 0), new seed; since T3 (R2.19), Shares or Coins for holdings, Shares by default.

## T4 (R2.22, R2.25)

- Customers feel quality cubed (`felt_quality`); a circle can make `output` × quality / 1000; a required purchase is 10 ± 8 units, drawn per (week, buyer, seller) with purpose `REQUIRED`; each DRI buys 5 units of its most appealing linked product when it holds none; visibility per resold product is 150‰ × its appeal / 1000, the best three counting.
- Bounds: income_max uses q + spread; stock_bound uses the largest capacity, `max_capacity()`.
- Traceability tab: per week and run, `observer::traceability` on the resale estimate: best-guess share, chance share, entropy and its maximum (thousandths of a bit, weighted by resale money), degree of anonymity.
