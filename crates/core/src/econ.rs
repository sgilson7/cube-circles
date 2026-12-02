//! The economy: one world stepped a week at a time (DESIGN.md, The week).
//!
//! Money is whole coins (CC-15). It enters only from outside customers and
//! leaves only through production costs and people's consumption; every
//! other movement is between circles or from a circle to its members, so
//! `money held = money at the start + money in - money out` every week
//! (`ledger_holds`). Goods enter by production and leave by sale to outside
//! customers or by spoilage.
//!
//! There is no licence fee and no recruitment commission (CC-16): the kinds
//! of movement are the closed list in `Kind`.
//!
//! The arrays are indexed by circle, person or cube (structure of arrays),
//! so several arrays share one index; clippy's range-loop lint is allowed
//! for that reason.
#![allow(clippy::needless_range_loop)]

use std::collections::{BTreeMap, VecDeque};

use serde::Serialize;

use crate::layout::{corner_neighbours, Layout, Link};
use crate::rng::Rng;

/// What each keyed draw is for (`Rng::keyed`).
pub mod purpose {
    pub const SKILL: u32 = 1;
    pub const MAIN_PRODUCT: u32 = 2;
    pub const TASTE: u32 = 3;
    pub const VARIANT: u32 = 4;
    pub const DRIFT: u32 = 5;
    pub const PERCEIVE: u32 = 6;
    pub const SLIP: u32 = 7;
    pub const EXCHANGE: u32 = 8;
    pub const REQUIRED: u32 = 9;
    pub const SCHEDULE: u32 = 10;
    pub const ACTIVATION: u32 = 11;
}

/// Every number a rule uses. Permille values are thousandths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Params {
    pub layout: Layout,
    /// Coins each circle starts with.
    pub start_cash: i64,
    /// Units a circle can make in a week.
    pub output: i64,
    /// Whether a circle's skill sets how much it can make (T4): `output` x
    /// quality / 1000, so a circle of skill 1400 can make 112 units where
    /// an average one makes 80. Off: every circle can make `output`.
    pub output_by_skill: bool,
    /// Whether a circle makes what it expects to sell (T2): last week's
    /// units of its own product sold (to customers or circles), raised by
    /// `plan_margin` permille, plus `plan_floor`, less the stock it still
    /// holds. Off: as much as its cash covers.
    pub plan_output: bool,
    pub plan_margin: i64,
    pub plan_floor: i64,
    /// Cost of a unit for a circle of skill 1000; a circle pays
    /// `base_cost * 1000 / quality`, rounded up.
    pub base_cost: i64,
    /// Units in each required purchase, on average.
    pub required_units: i64,
    /// How far a required purchase's size may be from the average, drawn
    /// for each buyer, seller and week and seen by no outsider (T4: "a
    /// certain amount", "obfuscated volume"). 0 makes every purchase the
    /// same size.
    pub required_spread: i64,
    /// Whether a required purchase is made at the seller's own posted price
    /// (CC-Q5 B) rather than its cube's reference price (CC-Q5 A).
    pub required_at_posted: bool,
    /// Whether required purchases happen (the observer's comparison run
    /// turns them off).
    pub required: bool,
    /// Whether a violated commitment carries over (T7): its units are
    /// added to what the buyer owes that seller the next time the two are
    /// linked. Off: a violation is only recorded.
    pub carry_over: bool,
    /// Whether a buyer that cannot pay may delegate the purchase (T7,
    /// Singh's delegate): the circle of its own cube with the most cash
    /// buys in its place and takes the goods, if it holds at least
    /// `delegate_margin` times the amount.
    pub delegate: bool,
    pub delegate_margin: i64,
    /// Whether a seller may release a buyer that cannot pay (T7, Singh's
    /// release): it does when the buyer kept its last `release_record`
    /// commitments to it and the seller holds at least `release_margin`
    /// times the amount. A release ends the commitment with nothing owed
    /// and starts the buyer's record again.
    pub release: bool,
    pub release_record: i64,
    pub release_margin: i64,
    /// Most units a DRI buys from one neighbour for resale in a week.
    pub optional_units: i64,
    /// Units a DRI buys each week of the most appealing product it is
    /// linked to, to sell beside its own for visibility, when it holds none
    /// (T4: "sell it so that their product can get visibility alongside
    /// it"). 0 turns this off.
    pub visibility_units: i64,
    /// Whether a resold product lends visibility in proportion to how much
    /// the customers like it (T4). Off: every resold product lends the same.
    pub visibility_appeal: bool,
    /// Most of a circle's cash spent on optional purchases in a week.
    pub optional_share: i64,
    /// Each cube's outside customers spend this much a week.
    pub budget: i64,
    /// Further rounds in which outside customers spend what sold-out
    /// offers could not take on the offers that still have stock (T2); 0
    /// leaves it unspent.
    pub market_rounds: i64,
    /// A variant this far from the customers' taste or further gets the
    /// floor appeal.
    pub radius: i64,
    /// How sharply customers prefer quality (T4): appeal follows quality
    /// raised to this power, so with 3 a product 1.5 times as good is
    /// liked 3.4 times as much (the superstar effect). 1 is in proportion.
    pub quality_power: u32,
    /// Appeal at or beyond the radius, permille of quality.
    pub appeal_floor: i64,
    /// Variants and tastes stay this close to the cube's main product.
    pub band: i64,
    /// Visibility a circle gains for each resold source, permille.
    pub visibility_step: i64,
    /// Resold sources that count towards visibility.
    pub visibility_sources: i64,
    pub spoil: i64,
    pub pay: i64,
    pub consume: i64,
    /// Largest weekly step of the customers' taste.
    pub drift: i64,
    /// How far a DRI of skill 1000 moves the variant towards the taste they
    /// perceive in a week.
    pub nudge: i64,
    /// How far a DRI of skill 700 misjudges the taste, at most.
    pub misjudge: i64,
    pub price_up: i64,
    pub price_down: i64,
    pub sell_high: i64,
    pub sell_low: i64,
    /// Whether a price moves with any sell-through (T2): by
    /// `(sell-through - sell_target) x price_gain / 1000` permille, at most
    /// `price_up` up or `price_down` down. Off: up above `sell_high`, down
    /// below `sell_low`, else held.
    pub smooth_price: bool,
    pub sell_target: i64,
    pub price_gain: i64,
    /// Largest random slip of a price for a DRI of skill 600, permille.
    pub slip: i64,
    pub price_start: i64,
    pub price_max: i64,
    pub skill_low: i64,
    pub skill_high: i64,
    /// The founders' circle and how much their members' skill is raised,
    /// permille. Strength 0 means no founders.
    pub founders: u32,
    pub founders_strength: i64,
    /// Research only (T8): how contacts are chosen. 0 the published weekly
    /// rotation; 1 frozen at week 0's contacts; 2 each cube's contact
    /// circle and each ring's contact cube drawn afresh every week (the same
    /// number of links as the published schedule).
    pub schedule: u32,
    /// Research only (T8): the chance, permille, that a scheduled link
    /// trades this week. A link that does not trade has no required
    /// purchases and no optional ones. 1000 keeps every link.
    pub link_activation: i64,
}

impl Params {
    pub fn defaults(layout: Layout) -> Params {
        Params {
            layout,
            start_cash: 8_000,
            output: 80,
            output_by_skill: true,
            plan_output: true,
            plan_margin: 200,
            plan_floor: 10,
            base_cost: 50,
            required_units: 10,
            required_spread: 8,
            required_at_posted: false,
            required: true,
            carry_over: false,
            delegate: false,
            delegate_margin: 2,
            release: false,
            release_record: 4,
            release_margin: 4,
            optional_units: 10,
            visibility_units: 5,
            visibility_appeal: true,
            optional_share: 200,
            budget: 64_000,
            market_rounds: 3,
            radius: 400,
            quality_power: 3,
            appeal_floor: 300,
            band: 200,
            visibility_step: 150,
            visibility_sources: 3,
            spoil: 100,
            pay: 100,
            consume: 100,
            drift: 20,
            nudge: 20,
            misjudge: 90,
            price_up: 50,
            price_down: 50,
            sell_high: 900,
            sell_low: 500,
            smooth_price: true,
            sell_target: 800,
            price_gain: 250,
            slip: 30,
            price_start: 100,
            price_max: 400,
            skill_low: 700,
            skill_high: 1300,
            founders: 0,
            founders_strength: 400,
            schedule: 0,
            link_activation: 1000,
        }
    }

    /// Whether these are the page's second rule set (T9): rigid commitments
    /// with delegation in a lean world.
    pub fn delegation(&self) -> bool {
        self.delegate
    }

    /// Switches between the published rules and the page's second rule set
    /// (T9): violated commitments carry over, a buyer that cannot pay
    /// delegates, and each cube's outside budget is `LEAN_BUDGET`, where the
    /// T7 experiment found delegation acting (R2.30). Off puts the three back
    /// to the published values; every other setting is kept.
    pub fn set_delegation(&mut self, on: bool) {
        let d = Params::defaults(self.layout);
        self.carry_over = on || d.carry_over;
        self.delegate = on || d.delegate;
        self.budget = if on { LEAN_BUDGET } else { d.budget };
    }

    /// The most money a circle can take in a week: the whole of its cube's
    /// outside budget, plus every link's required and optional sales at the
    /// highest price. A circle has at most 8 links: 3 cube edges, 2 ring
    /// links and 3 edges of the cube of rings.
    pub fn income_max(&self) -> i64 {
        // A carried-over purchase can double what one link owes (T7).
        let carry = if self.carry_over { 2 } else { 1 };
        let required = carry * (self.required_units + self.required_spread);
        self.budget + 8 * (required + self.optional_units) * self.price_max
    }
    /// A circle's cash after pay stays below this (CC-14): pay takes at
    /// least a tenth, so cash after pay is at most nine tenths of (cash +
    /// income), whose fixed point is 9 x income_max.
    pub fn cash_bound(&self) -> i64 {
        9 * self.income_max() + 1000
    }
    /// A person's savings stay below this: pay per person is at most
    /// (cash before pay) / (10 x people) rounded up, cash before pay is at
    /// most cash_bound + income_max, and consumption takes a tenth.
    pub fn savings_bound(&self) -> i64 {
        9 * ((self.cash_bound() + self.income_max()) / (10 * self.layout.people as i64) + 1)
    }
    /// A stock of goods stays below this: a week adds at most the output
    /// plus every link's required and optional purchases, and spoilage takes
    /// a tenth, rounded up.
    pub fn max_capacity(&self) -> i64 {
        if self.output_by_skill {
            // the most skilled member, raised by the founders' strength
            self.output * self.skill_high * (1000 + self.founders_strength.max(0)) / 1_000_000
        } else {
            self.output
        }
    }
    pub fn stock_bound(&self) -> i64 {
        9 * (self.max_capacity() + 8 * (self.required_units + self.required_spread + self.optional_units))
    }
}

/// The closed list of ways money or goods move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Kind {
    Required,
    Optional,
    Outside,
    Production,
    Pay,
    Consumption,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Required,
        Kind::Optional,
        Kind::Outside,
        Kind::Production,
        Kind::Pay,
        Kind::Consumption,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Kind::Required => "required",
            Kind::Optional => "optional",
            Kind::Outside => "outside",
            Kind::Production => "production",
            Kind::Pay => "pay",
            Kind::Consumption => "consumption",
        }
    }
}

/// How a required purchase ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Status {
    /// Goods and money moved in full.
    Discharged,
    /// The seller had fewer units than required; what there was moved.
    Short,
    /// The buyer could not pay; nothing moved.
    Violated,
    /// The buyer could not pay and the seller let it off (T7); nothing
    /// moved and nothing is owed.
    Released,
    /// The buyer could not pay and a circle of its cube bought in its
    /// place (T7); the money and goods moved between that circle and the
    /// seller.
    Delegated,
    /// Not a commitment.
    Plain,
}

/// Each cube's outside budget under the page's second rule set (T9): the
/// budget of the T7 experiment's comparison, where delegation acts (R2.30).
pub const LEAN_BUDGET: i64 = 32_000;

/// Who is on each end of a movement besides circles.
pub const OUTSIDE: u32 = u32::MAX;
pub const SINK: u32 = u32::MAX - 1;

/// One movement of money (and goods, when units is above 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tx {
    pub week: u32,
    pub kind: Kind,
    /// The payer: a circle, OUTSIDE, or for consumption the circle whose
    /// members spent.
    pub from: u32,
    /// The payee: a circle, SINK, or for pay the circle whose members
    /// were paid.
    pub to: u32,
    pub units: i64,
    pub amount: i64,
    /// For an outside sale, the circle whose product was sold.
    pub source: u32,
    pub status: Status,
}

/// A required purchase for one week: one per key (week, buyer, seller).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Commitment {
    pub week: u32,
    pub buyer: u32,
    pub seller: u32,
    pub units: i64,
    pub price: i64,
    pub status: Status,
    /// The circle that paid: the buyer, or the circle it delegated to.
    pub payer: u32,
}

/// Units of another circle's product held for resale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lot {
    pub source: u32,
    pub units: i64,
}

/// One week's totals for a whole world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Totals {
    pub outside_in: i64,
    pub production: i64,
    pub consumption: i64,
    pub pay: i64,
    pub required_money: i64,
    pub optional_money: i64,
    pub discharged: u32,
    pub short: u32,
    pub violated: u32,
    pub released: u32,
    pub delegated: u32,
    pub optional_count: u32,
    pub outside_units: i64,
    pub spoiled: i64,
    pub produced: i64,
    pub prices_changed: u32,
}

/// One week's inter-circle payment, for the observer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flow {
    pub buyer: u32,
    pub seller: u32,
    pub amount: i64,
    pub required: bool,
}

/// Weeks of transactions kept for the page.
pub const TX_WEEKS: usize = 26;
/// Weeks of each person's savings kept for the page.
pub const PERSON_WEEKS: usize = 52;

#[derive(Debug, Clone)]
pub struct World {
    pub params: Params,
    pub seed: u64,
    /// Weeks run so far; the next step runs week number `week`.
    pub week: u32,
    /// Whether to keep transactions and people's histories (the main run).
    pub record: bool,

    pub skill: Vec<i64>,
    pub savings: Vec<i64>,
    pub paid_last: Vec<i64>,

    pub cash: Vec<i64>,
    pub own: Vec<i64>,
    pub lots: Vec<Vec<Lot>>,
    pub price: Vec<i64>,
    pub cost: Vec<i64>,
    pub quality: Vec<i64>,
    pub variant: Vec<i64>,
    pub sold: Vec<i64>,
    pub offered: Vec<i64>,
    /// Units of each circle's own product sold this week, to customers or
    /// to other circles; next week's plan starts from it.
    pub moved: Vec<i64>,
    pub visibility: Vec<i64>,
    pub revenue_week: Vec<i64>,
    pub spent_week: Vec<i64>,

    pub main_product: Vec<i64>,
    pub taste: Vec<i64>,
    pub reference: Vec<i64>,

    pub money_start: i64,
    pub money_in: i64,
    pub money_out: i64,

    pub links: Vec<Link>,
    /// This week's scheduled links before `link_activation` drops any (T8);
    /// equal to `links` by default.
    pub scheduled: Vec<Link>,
    pub commitments: Vec<Commitment>,
    /// Units a buyer still owes a seller from violated commitments, added
    /// to its next purchase from that seller (T7, `carry_over`).
    pub backlog: BTreeMap<(u32, u32), i64>,
    /// Commitments in a row each buyer has kept to each seller (T7,
    /// `release`).
    pub kept: BTreeMap<(u32, u32), i64>,
    pub flows: Vec<Flow>,
    pub txs: VecDeque<Vec<Tx>>,
    pub totals: Vec<Totals>,
    /// Per week, per circle: wealth (cash plus members' savings), price,
    /// revenue, profit.
    pub wealth: Vec<Vec<i32>>,
    pub prices: Vec<Vec<i32>>,
    pub revenue: Vec<Vec<i32>>,
    pub profit: Vec<Vec<i32>>,
    pub person_savings: VecDeque<Vec<i32>>,
}

/// How much outside customers like a product: its quality, scaled from the
/// floor (at or beyond the radius from their taste) up to full (on it).
pub fn appeal(quality: i64, variant: i64, taste: i64, radius: i64, floor: i64) -> i64 {
    let d = (variant - taste).abs();
    let near = (radius - d).max(0);
    quality * (floor + (1000 - floor) * near / radius) / 1000
}

/// Quality as customers feel it, permille: `quality^power / 1000^(power-1)`.
pub fn felt_quality(quality: i64, power: u32) -> i64 {
    let mut q = quality;
    for _ in 1..power.max(1) {
        q = q * quality / 1000;
    }
    q
}

/// Splits `total` in proportion to `weights`, in whole coins, giving the
/// leftover coins one each to the largest remainders (lower index first on
/// a tie). The parts add to `total` exactly when any weight is above 0.
pub fn split(total: i64, weights: &[i64]) -> Vec<i64> {
    let sum: i128 = weights.iter().map(|&w| w as i128).sum();
    if sum <= 0 {
        return vec![0; weights.len()];
    }
    let mut parts = Vec::with_capacity(weights.len());
    let mut rems = Vec::with_capacity(weights.len());
    for (i, &w) in weights.iter().enumerate() {
        let num = total as i128 * w as i128;
        parts.push((num / sum) as i64);
        rems.push((num % sum, i));
    }
    let given: i64 = parts.iter().sum();
    rems.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    for k in 0..(total - given) as usize {
        parts[rems[k].1] += 1;
    }
    parts
}

/// The lower median: the middle value, or the lower of the two middle ones.
pub fn lower_median(values: &[i64]) -> i64 {
    let mut v = values.to_vec();
    v.sort();
    v[(v.len() - 1) / 2]
}

/// The next week's price from this week's sell-through (permille), before
/// the slip. With `smooth_price`, it moves in proportion to how far the
/// sell-through is from the target, within the largest steps. Without it,
/// up a step when nearly everything sold, down a step when under half did,
/// else held. A move is at least one coin.
pub fn price_step(price: i64, sell_through: i64, p: &Params) -> i64 {
    if p.smooth_price {
        let permille =
            ((sell_through - p.sell_target) * p.price_gain / 1000).clamp(-p.price_down, p.price_up);
        let change = price * permille / 1000;
        if change == 0 {
            price + permille.signum()
        } else {
            price + change
        }
    } else if sell_through >= p.sell_high {
        price + (price * p.price_up / 1000).max(1)
    } else if sell_through < p.sell_low {
        price - (price * p.price_down / 1000).max(1)
    } else {
        price
    }
}

/// The largest slip, permille, for a DRI of this skill: the full slip at
/// skill 600, none at 1400 or above.
pub fn slip_size(skill: i64, p: &Params) -> i64 {
    p.slip * (1400 - skill).max(0) / 800
}

fn add_lot(lots: &mut Vec<Lot>, source: u32, units: i64) {
    match lots.iter_mut().find(|l| l.source == source) {
        Some(l) => l.units += units,
        None => lots.push(Lot { source, units }),
    }
}

/// A tenth (or the given share) rounded up, so a stock or a balance always
/// shrinks while above 0.
fn share_up(amount: i64, permille: i64) -> i64 {
    (amount * permille + 999) / 1000
}

impl World {
    pub fn new(params: Params, seed: u64, record: bool) -> World {
        let l = params.layout;
        let circles = l.circles() as usize;
        let persons = l.persons() as usize;
        let cubes = l.all_cubes() as usize;
        let mut skill = vec![0; persons];
        for p in 0..persons {
            let mut r = Rng::keyed(seed, 0, p as u32, purpose::SKILL);
            skill[p] = r.between(params.skill_low as i32, params.skill_high as i32) as i64;
            if params.founders_strength > 0 && l.circle_of_person(p as u32) == params.founders {
                skill[p] = skill[p] * (1000 + params.founders_strength) / 1000;
            }
        }
        let mut main_product = vec![0; cubes];
        let mut taste = vec![0; cubes];
        for k in 0..cubes {
            main_product[k] = Rng::keyed(seed, 0, k as u32, purpose::MAIN_PRODUCT).below(10_000) as i64;
            let b = params.band as i32;
            taste[k] = main_product[k] + Rng::keyed(seed, 0, k as u32, purpose::TASTE).between(-b, b) as i64;
        }
        let mut quality = vec![0; circles];
        let mut cost = vec![0; circles];
        let mut variant = vec![0; circles];
        for c in 0..circles {
            let members: i64 = (0..l.people).map(|m| skill[l.person(c as u32, m) as usize]).sum();
            quality[c] = members / l.people as i64;
            cost[c] = (params.base_cost * 1000 + quality[c] - 1) / quality[c];
            let b = params.band as i32;
            variant[c] =
                main_product[c / 8] + Rng::keyed(seed, 0, c as u32, purpose::VARIANT).between(-b, b) as i64;
        }
        let money_start = params.start_cash * circles as i64;
        World {
            seed,
            week: 0,
            record,
            skill,
            savings: vec![0; persons],
            paid_last: vec![0; persons],
            cash: vec![params.start_cash; circles],
            own: vec![0; circles],
            lots: vec![Vec::new(); circles],
            price: vec![params.price_start; circles],
            cost,
            quality,
            variant,
            sold: vec![0; circles],
            offered: vec![0; circles],
            moved: vec![params.output; circles],
            visibility: vec![1000; circles],
            revenue_week: vec![0; circles],
            spent_week: vec![0; circles],
            reference: vec![params.price_start; cubes],
            main_product,
            taste,
            money_start,
            money_in: 0,
            money_out: 0,
            links: Vec::new(),
            scheduled: Vec::new(),
            commitments: Vec::new(),
            backlog: BTreeMap::new(),
            kept: BTreeMap::new(),
            flows: Vec::new(),
            txs: VecDeque::new(),
            totals: Vec::new(),
            wealth: Vec::new(),
            prices: Vec::new(),
            revenue: Vec::new(),
            profit: Vec::new(),
            person_savings: VecDeque::new(),
            params,
        }
    }

    pub fn layout(&self) -> Layout {
        self.params.layout
    }

    /// Money held now: every circle's cash and every person's savings.
    pub fn money_held(&self) -> i64 {
        self.cash.iter().sum::<i64>() + self.savings.iter().sum::<i64>()
    }

    /// The ledger identity (CC-15).
    pub fn ledger_holds(&self) -> bool {
        self.money_held() == self.money_start + self.money_in - self.money_out
    }

    /// A circle's wealth: its cash and its members' savings.
    pub fn wealth_of(&self, circle: u32) -> i64 {
        let l = self.layout();
        self.cash[circle as usize]
            + (0..l.people)
                .map(|m| self.savings[l.person(circle, m) as usize])
                .sum::<i64>()
    }

    /// Units held for sale: the circle's own product and its resale lots.
    pub fn stock_of(&self, circle: u32) -> i64 {
        self.own[circle as usize] + self.lots[circle as usize].iter().map(|l| l.units).sum::<i64>()
    }

    pub fn dri(&self, circle: u32, week: u32) -> u32 {
        let l = self.layout();
        l.person(circle, l.dri_member(week))
    }

    /// The circles linked to `circle` this week.
    pub fn partners(&self, circle: u32) -> Vec<u32> {
        partners_in(&self.links, circle)
    }

    fn appeal_in_cube(&self, source: u32, cube: usize) -> i64 {
        let p = &self.params;
        appeal(
            felt_quality(self.quality[source as usize], p.quality_power),
            self.variant[source as usize],
            self.taste[cube],
            p.radius,
            p.appeal_floor,
        )
    }

    /// Last week's sell-through, permille; 0 before any market.
    pub fn sell_through(&self, circle: u32) -> i64 {
        let c = circle as usize;
        if self.offered[c] == 0 {
            0
        } else {
            self.sold[c] * 1000 / self.offered[c]
        }
    }

    /// Runs one week (DESIGN.md, The week, steps 1 to 10).
    pub fn step(&mut self) {
        let w = self.week;
        let l = self.layout();
        let p = self.params.clone();
        let circles = l.circles() as usize;
        let mut txs: Vec<Tx> = Vec::new();
        let mut t = Totals::default();
        self.commitments.clear();
        self.flows.clear();
        self.revenue_week = vec![0; circles];
        self.spent_week = vec![0; circles];
        let mut produced_cost = vec![0i64; circles];
        let last_moved = std::mem::replace(&mut self.moved, vec![0; circles]);

        // 1. Rotate: this week's links follow the contact circles and cubes.
        self.scheduled = self.schedule_links(w);
        self.links = self.active_links(w);

        // 2. Produce what cash covers.
        for c in 0..circles {
            let mut units = self.capacity(c as u32).min(self.cash[c] / self.cost[c]);
            if p.plan_output {
                let plan = last_moved[c] * (1000 + p.plan_margin) / 1000 + p.plan_floor - self.own[c];
                units = units.min(plan.max(0));
            }
            if units > 0 {
                let amount = units * self.cost[c];
                self.cash[c] -= amount;
                self.own[c] += units;
                self.money_out += amount;
                produced_cost[c] = amount;
                t.production += amount;
                t.produced += units;
                txs.push(Tx {
                    week: w,
                    kind: Kind::Production,
                    from: c as u32,
                    to: SINK,
                    units,
                    amount,
                    source: c as u32,
                    status: Status::Plain,
                });
            }
        }

        // 3. Each cube's reference price: the lower median of its circles'
        // posted prices.
        for k in 0..l.all_cubes() as usize {
            self.reference[k] = lower_median(&self.price[k * 8..k * 8 + 8]);
        }

        // 4. Required purchases, each link both ways, as commitments.
        if p.required {
            let links = self.links.clone();
            for (i, link) in links.iter().enumerate() {
                let pairs = if (w as usize + i).is_multiple_of(2) {
                    [(link.a, link.b), (link.b, link.a)]
                } else {
                    [(link.b, link.a), (link.a, link.b)]
                };
                for (buyer, seller) in pairs {
                    let c = self.required_purchase(w, buyer, seller, &mut txs, &mut t);
                    self.commitments.push(c);
                }
            }
        }

        // 5. Optional resale: each DRI buys from neighbours whose product
        // should sell at a margin. Circles take turns from a rotating start.
        for n in 0..circles {
            let c = ((n + w as usize * 37) % circles) as u32;
            self.optional_purchases(w, c, &mut txs, &mut t);
        }

        // 6. Outside customers spend each cube's budget.
        for k in 0..l.all_cubes() as usize {
            self.outside_market(w, k, &mut txs, &mut t);
        }

        // 7. Spoilage.
        for c in 0..circles {
            let s = share_up(self.own[c], p.spoil);
            self.own[c] -= s;
            t.spoiled += s;
            for lot in self.lots[c].iter_mut() {
                let s = share_up(lot.units, p.spoil);
                lot.units -= s;
                t.spoiled += s;
            }
            self.lots[c].retain(|lot| lot.units > 0);
        }

        // 8. Pay and consumption.
        let people = l.people as i64;
        for c in 0..circles {
            let mut each = (share_up(self.cash[c], p.pay) + people - 1) / people;
            if each * people > self.cash[c] {
                each = self.cash[c] / people;
            }
            let pay = each * people;
            self.cash[c] -= pay;
            t.pay += pay;
            let mut consumed = 0;
            for m in 0..l.people {
                let person = l.person(c as u32, m) as usize;
                self.savings[person] += each;
                self.paid_last[person] = each;
                let eat = share_up(self.savings[person], p.consume);
                self.savings[person] -= eat;
                consumed += eat;
            }
            self.money_out += consumed;
            t.consumption += consumed;
            if pay > 0 {
                txs.push(Tx {
                    week: w,
                    kind: Kind::Pay,
                    from: c as u32,
                    to: c as u32,
                    units: 0,
                    amount: pay,
                    source: c as u32,
                    status: Status::Plain,
                });
            }
            if consumed > 0 {
                txs.push(Tx {
                    week: w,
                    kind: Kind::Consumption,
                    from: c as u32,
                    to: SINK,
                    units: 0,
                    amount: consumed,
                    source: c as u32,
                    status: Status::Plain,
                });
            }
        }

        // 9. Taste drifts; each DRI moves the variant towards the taste as
        // they perceive it.
        for k in 0..l.all_cubes() as usize {
            let step =
                Rng::keyed(self.seed, w, k as u32, purpose::DRIFT).between(-(p.drift as i32), p.drift as i32);
            let lo = self.main_product[k] - p.band;
            let hi = self.main_product[k] + p.band;
            self.taste[k] = (self.taste[k] + step as i64).clamp(lo, hi);
        }
        for c in 0..circles {
            let k = c / 8;
            let skill = self.skill[self.dri(c as u32, w) as usize];
            let err = (p.misjudge * (1400 - skill).max(0) / 700) as i32;
            let seen = self.taste[k]
                + Rng::keyed(self.seed, w, c as u32, purpose::PERCEIVE).between(-err, err) as i64;
            let reach = p.nudge * skill / 1000;
            let gap = seen - self.variant[c];
            let mv = gap.clamp(-reach, reach);
            let lo = self.main_product[k] - p.band;
            let hi = self.main_product[k] + p.band;
            self.variant[c] = (self.variant[c] + mv).clamp(lo, hi);
        }

        // 10. Next week's price.
        for c in 0..circles {
            let st = self.sell_through(c as u32);
            let skill = self.skill[self.dri(c as u32, w) as usize];
            let mut next = price_step(self.price[c], st, &p);
            let s = slip_size(skill, &p) as i32;
            let slip = Rng::keyed(self.seed, w, c as u32, purpose::SLIP).between(-s, s) as i64;
            next += next * slip / 1000;
            next = next.clamp(self.cost[c], p.price_max);
            if next != self.price[c] {
                t.prices_changed += 1;
            }
            self.price[c] = next;
        }

        // Records.
        let wealth: Vec<i64> = (0..circles as u32).map(|c| self.wealth_of(c)).collect();
        self.wealth.push(wealth.iter().map(|&v| v as i32).collect());
        self.prices.push(self.price.iter().map(|&v| v as i32).collect());
        if self.record {
            self.revenue
                .push(self.revenue_week.iter().map(|&v| v as i32).collect());
            self.profit.push(
                (0..circles)
                    .map(|c| (self.revenue_week[c] - self.spent_week[c] - produced_cost[c]) as i32)
                    .collect(),
            );
            self.person_savings
                .push_back(self.savings.iter().map(|&v| v as i32).collect());
            if self.person_savings.len() > PERSON_WEEKS {
                self.person_savings.pop_front();
            }
            self.txs.push_back(txs);
            if self.txs.len() > TX_WEEKS {
                self.txs.pop_front();
            }
        }
        self.totals.push(t);
        self.week += 1;
    }

    /// The week's scheduled links under `schedule` (T8).
    pub fn schedule_links(&self, w: u32) -> Vec<Link> {
        let l = self.layout();
        match self.params.schedule {
            0 => l.links(w),
            1 => l.links(0),
            _ => {
                let corners: Vec<u32> = (0..l.all_cubes())
                    .map(|k| Rng::keyed(self.seed, w, k, purpose::SCHEDULE).below(8))
                    .collect();
                let cubes: Vec<u32> = (0..crate::layout::RINGS)
                    .map(|r| Rng::keyed(self.seed, w, l.all_cubes() + r, purpose::SCHEDULE).below(l.cubes))
                    .collect();
                l.links_with(&corners, &cubes)
            }
        }
    }

    /// The scheduled links that trade this week: each kept with chance
    /// `link_activation` permille, drawn by link position (T8).
    pub fn active_links(&self, w: u32) -> Vec<Link> {
        let a = self.params.link_activation;
        if a >= 1000 {
            return self.scheduled.clone();
        }
        self.scheduled
            .iter()
            .enumerate()
            .filter(|(i, _)| {
                (Rng::keyed(self.seed, w, *i as u32, purpose::ACTIVATION).below(1000) as i64) < a
            })
            .map(|(_, k)| *k)
            .collect()
    }

    /// One required purchase: this week's draw plus anything carried over
    /// from a violated commitment between the two (T7).
    fn required_purchase(
        &mut self,
        w: u32,
        buyer: u32,
        seller: u32,
        txs: &mut Vec<Tx>,
        t: &mut Totals,
    ) -> Commitment {
        let carried = self.backlog.remove(&(buyer, seller)).unwrap_or(0);
        let owed = self.required_size(w, buyer, seller) + carried;
        self.commit(w, buyer, seller, owed, txs, t)
    }

    /// The circle of `buyer`'s own cube that would buy `amount` in its
    /// place: the one with the most cash, if that is at least
    /// `delegate_margin` times the amount (the lowest number on a tie).
    /// Never the seller.
    pub fn delegate_for(&self, buyer: u32, seller: u32, amount: i64) -> Option<u32> {
        let base = buyer / 8 * 8;
        let need = self.params.delegate_margin * amount;
        corner_neighbours(buyer % 8)
            .iter()
            .map(|&k| base + k)
            .filter(|&d| d != seller && self.cash[d as usize] >= need)
            .max_by(|&a, &b| self.cash[a as usize].cmp(&self.cash[b as usize]).then(b.cmp(&a)))
    }

    /// Whether `seller` lets `buyer` off a purchase of `amount` it cannot
    /// pay: the buyer kept its last `release_record` commitments to this
    /// seller, and the seller holds at least `release_margin` times the
    /// amount.
    pub fn would_release(&self, buyer: u32, seller: u32, amount: i64) -> bool {
        let record = self.kept.get(&(buyer, seller)).copied().unwrap_or(0);
        record >= self.params.release_record
            && self.cash[seller as usize] >= self.params.release_margin * amount
    }

    fn commit(
        &mut self,
        w: u32,
        buyer: u32,
        seller: u32,
        owed: i64,
        txs: &mut Vec<Tx>,
        t: &mut Totals,
    ) -> Commitment {
        let (b, s) = (buyer as usize, seller as usize);
        let price = if self.params.required_at_posted {
            self.price[s]
        } else {
            self.reference[s / 8]
        };
        let units = owed.min(self.own[s]);
        let amount = units * price;
        // A buyer that cannot pay first asks its cube (the debtor's move),
        // then the seller may let it off (the creditor's move).
        let mut payer = buyer;
        let status = if self.cash[b] < amount {
            let delegate = if self.params.delegate {
                self.delegate_for(buyer, seller, amount)
            } else {
                None
            };
            if let Some(d) = delegate {
                payer = d;
                Status::Delegated
            } else if self.params.release && self.would_release(buyer, seller, amount) {
                Status::Released
            } else {
                Status::Violated
            }
        } else if units < owed {
            Status::Short
        } else {
            Status::Discharged
        };
        match status {
            Status::Violated => t.violated += 1,
            Status::Released => t.released += 1,
            Status::Delegated => t.delegated += 1,
            Status::Short => t.short += 1,
            _ => t.discharged += 1,
        }
        let record = self.kept.entry((buyer, seller)).or_insert(0);
        match status {
            Status::Discharged | Status::Short => *record += 1,
            Status::Violated | Status::Released => *record = 0,
            _ => {}
        }
        // What carries over is at most one purchase's worth, so a buyer that
        // keeps failing owes a bounded amount.
        if status == Status::Violated && self.params.carry_over {
            let most = self.params.required_units + self.params.required_spread;
            self.backlog.insert((buyer, seller), owed.min(most));
        }
        let moves = matches!(status, Status::Discharged | Status::Short | Status::Delegated);
        let p = payer as usize;
        if moves && units > 0 {
            self.cash[p] -= amount;
            self.cash[s] += amount;
            self.own[s] -= units;
            self.moved[s] += units;
            add_lot(&mut self.lots[p], seller, units);
            self.revenue_week[s] += amount;
            self.spent_week[p] += amount;
            t.required_money += amount;
            self.flows.push(Flow {
                buyer: payer,
                seller,
                amount,
                required: true,
            });
        }
        txs.push(Tx {
            week: w,
            kind: Kind::Required,
            from: payer,
            to: seller,
            units: if moves { units } else { 0 },
            amount: if moves { amount } else { 0 },
            source: seller,
            status,
        });
        Commitment {
            week: w,
            buyer,
            seller,
            units: owed,
            price,
            status,
            payer,
        }
    }

    /// The expected margin on a unit of `from`'s product resold by `circle`:
    /// what it should fetch (the circle's price, scaled by its last
    /// sell-through and by how much more or less the customers like the
    /// other product) less what it costs.
    pub fn resale_margin(&self, circle: u32, from: u32) -> i64 {
        let k = circle as usize / 8;
        let mine = self.appeal_in_cube(circle, k).max(1);
        let theirs = self.appeal_in_cube(from, k);
        self.price[circle as usize] * self.sell_through(circle) / 1000 * theirs / mine
            - self.price[from as usize]
    }

    fn optional_purchases(&mut self, w: u32, circle: u32, txs: &mut Vec<Tx>, t: &mut Totals) {
        let p = self.params.clone();
        let c = circle as usize;
        let mut budget = self.cash[c] * p.optional_share / 1000;
        let mut options: Vec<(i64, u32)> = self
            .partners(circle)
            .into_iter()
            .map(|n| (self.resale_margin(circle, n), n))
            .filter(|(m, _)| *m > 0)
            .collect();
        options.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        for (_, n) in options {
            self.buy_resale(w, circle, n, p.optional_units, &mut budget, txs, t);
        }
        // Visibility: the most appealing product this circle is linked to,
        // bought in a small lot when the circle holds none of it, whatever
        // its margin (T4).
        if p.visibility_units > 0 {
            let k = c / 8;
            let best = self.partners(circle).into_iter().max_by(|&a, &b| {
                self.appeal_in_cube(a, k)
                    .cmp(&self.appeal_in_cube(b, k))
                    .then(b.cmp(&a))
            });
            if let Some(n) = best {
                let held = self.lots[c].iter().any(|l| l.source == n && l.units > 0);
                if !held {
                    self.buy_resale(w, circle, n, p.visibility_units, &mut budget, txs, t);
                }
            }
        }
    }

    /// One optional purchase of up to `cap` units of `n`'s product at its
    /// posted price, within `budget`; false when nothing was bought.
    #[allow(clippy::too_many_arguments)]
    fn buy_resale(
        &mut self,
        w: u32,
        circle: u32,
        n: u32,
        cap: i64,
        budget: &mut i64,
        txs: &mut Vec<Tx>,
        t: &mut Totals,
    ) -> bool {
        let c = circle as usize;
        let s = n as usize;
        let units = cap.min(self.own[s]).min(*budget / self.price[s]);
        if units <= 0 {
            return false;
        }
        let amount = units * self.price[s];
        *budget -= amount;
        self.cash[c] -= amount;
        self.cash[s] += amount;
        self.own[s] -= units;
        self.moved[s] += units;
        add_lot(&mut self.lots[c], n, units);
        self.revenue_week[s] += amount;
        self.spent_week[c] += amount;
        t.optional_money += amount;
        t.optional_count += 1;
        self.flows.push(Flow {
            buyer: circle,
            seller: n,
            amount,
            required: false,
        });
        txs.push(Tx {
            week: w,
            kind: Kind::Optional,
            from: circle,
            to: n,
            units,
            amount,
            source: n,
            status: Status::Plain,
        });
        true
    }

    /// Visibility, permille: more for each distinct product resold, up to a
    /// limit (CC-6).
    pub fn visibility_now(&self, circle: u32) -> i64 {
        let p = &self.params;
        if p.visibility_appeal {
            // each resold product lends the step scaled by how much this
            // cube's customers like it; the best few count
            let k = circle as usize / 8;
            let mut lent: Vec<i64> = self.lots[circle as usize]
                .iter()
                .filter(|l| l.units > 0)
                .map(|l| p.visibility_step * self.appeal_in_cube(l.source, k) / 1000)
                .collect();
            lent.sort_by(|a, b| b.cmp(a));
            return 1000 + lent.iter().take(p.visibility_sources as usize).sum::<i64>();
        }
        let sources = self.lots[circle as usize].iter().filter(|l| l.units > 0).count() as i64;
        1000 + p.visibility_step * sources.min(p.visibility_sources)
    }

    /// The most a circle can make in a week.
    pub fn capacity(&self, circle: u32) -> i64 {
        let p = &self.params;
        if p.output_by_skill {
            p.output * self.quality[circle as usize] / 1000
        } else {
            p.output
        }
    }

    /// The size of the required purchase `buyer` owes `seller` in week `w`:
    /// the average plus a private draw within the spread, never below 1.
    pub fn required_size(&self, w: u32, buyer: u32, seller: u32) -> i64 {
        let p = &self.params;
        if p.required_spread <= 0 {
            return p.required_units;
        }
        let entity = buyer * self.layout().circles() + seller;
        let d = Rng::keyed(self.seed, w, entity, purpose::REQUIRED)
            .between(-(p.required_spread as i32), p.required_spread as i32) as i64;
        (p.required_units + d).max(1)
    }

    fn outside_market(&mut self, w: u32, cube: usize, txs: &mut Vec<Tx>, t: &mut Totals) {
        let p = self.params.clone();
        // (seller, source, units, lot index or none for own stock)
        let mut offers: Vec<(usize, u32, i64, Option<usize>)> = Vec::new();
        for c in cube * 8..cube * 8 + 8 {
            self.visibility[c] = self.visibility_now(c as u32);
            self.offered[c] = self.stock_of(c as u32);
            self.sold[c] = 0;
            if self.own[c] > 0 {
                offers.push((c, c as u32, self.own[c], None));
            }
            for (i, lot) in self.lots[c].iter().enumerate() {
                if lot.units > 0 {
                    offers.push((c, lot.source, lot.units, Some(i)));
                }
            }
        }
        let weights: Vec<i64> = offers
            .iter()
            .map(|&(c, s, _, _)| self.appeal_in_cube(s, cube) * self.visibility[c] / self.price[c])
            .collect();
        // The budget is shared by weight; what an offer cannot take (it
        // sold out) is shared again over the offers with stock left, for
        // `market_rounds` more rounds. What is left after that is unspent.
        let mut left_units: Vec<i64> = offers.iter().map(|o| o.2).collect();
        let mut took = vec![0i64; offers.len()];
        let mut left = p.budget;
        for _ in 0..1 + p.market_rounds.max(0) {
            let live: Vec<i64> = (0..offers.len())
                .map(|i| if left_units[i] > 0 { weights[i] } else { 0 })
                .collect();
            let spend = split(left, &live);
            let mut spent = 0;
            for i in 0..offers.len() {
                let c = offers[i].0;
                let take = left_units[i].min(spend[i] / self.price[c]);
                if take > 0 {
                    left_units[i] -= take;
                    took[i] += take;
                    spent += take * self.price[c];
                }
            }
            left -= spent;
            if spent == 0 {
                break;
            }
        }
        for (i, &(c, source, _, lot)) in offers.iter().enumerate() {
            let take = took[i];
            if take <= 0 {
                continue;
            }
            let amount = take * self.price[c];
            match lot {
                None => {
                    self.own[c] -= take;
                    self.moved[c] += take;
                }
                Some(j) => self.lots[c][j].units -= take,
            }
            self.cash[c] += amount;
            self.money_in += amount;
            self.sold[c] += take;
            self.revenue_week[c] += amount;
            t.outside_in += amount;
            t.outside_units += take;
            txs.push(Tx {
                week: w,
                kind: Kind::Outside,
                from: OUTSIDE,
                to: c as u32,
                units: take,
                amount,
                source,
                status: Status::Plain,
            });
        }
    }

    /// The founders' share of all wealth at the end of week `week` (1-based
    /// count of weeks run), permille.
    pub fn share_of(&self, circle: u32, week: usize) -> i64 {
        if week == 0 || week > self.wealth.len() {
            return 0;
        }
        let row = &self.wealth[week - 1];
        let total: i64 = row.iter().map(|&v| v as i64).sum();
        if total <= 0 {
            0
        } else {
            row[circle as usize] as i64 * 1000 / total
        }
    }
}

/// The circles joined to `circle` by any of `links`.
pub fn partners_in(links: &[Link], circle: u32) -> Vec<u32> {
    let mut out: Vec<u32> = links
        .iter()
        .filter_map(|l| {
            if l.a == circle {
                Some(l.b)
            } else if l.b == circle {
                Some(l.a)
            } else {
                None
            }
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Params {
        Params::defaults(Layout { people: 8, cubes: 8 })
    }

    #[test]
    fn appeal_is_full_on_the_taste_and_the_floor_beyond_the_radius() {
        // quality 1000 on the taste: 1000 x (300 + 700) / 1000 = 1000
        assert_eq!(appeal(1000, 50, 50, 400, 300), 1000);
        // half the radius away: 300 + 700 x 200 / 400 = 650
        assert_eq!(appeal(1000, 250, 50, 400, 300), 650);
        // beyond the radius: the floor, 300
        assert_eq!(appeal(1000, 900, 50, 400, 300), 300);
        // quality 1200 at the floor: 1200 x 300 / 1000 = 360
        assert_eq!(appeal(1200, -900, 50, 400, 300), 360);
    }

    #[test]
    fn split_gives_whole_coins_in_proportion_and_adds_up() {
        // 10 over weights 1 and 2: 3.33 and 6.67, so 3 and 7
        assert_eq!(split(10, &[1, 2]), vec![3, 7]);
        // twice the weight, twice the share
        assert_eq!(split(64_000, &[2, 1, 1]), vec![32_000, 16_000, 16_000]);
        // 10 over three equal weights: 3, 3, 3 and the leftover coin to the first
        assert_eq!(split(10, &[5, 5, 5]), vec![4, 3, 3]);
        assert_eq!(split(10, &[0, 0]), vec![0, 0]);
    }

    #[test]
    fn the_lower_median_of_a_hand_made_set() {
        assert_eq!(lower_median(&[120, 90, 100, 300, 95, 110, 80, 105]), 100);
        assert_eq!(lower_median(&[3, 1, 2]), 2);
    }

    #[test]
    fn price_steps_up_down_or_holds_by_sell_through() {
        let mut p = small();
        p.smooth_price = false;
        // 95% sold: 100 + 5% = 105
        assert_eq!(price_step(100, 950, &p), 105);
        // 40% sold: 100 - 5% = 95
        assert_eq!(price_step(100, 400, &p), 95);
        // 70% sold: held
        assert_eq!(price_step(100, 700, &p), 100);
        // a step is at least a coin: 10 x 5% = 0.5, so 11
        assert_eq!(price_step(10, 1000, &p), 11);
    }

    #[test]
    fn a_price_moves_with_any_sell_through() {
        let p = small();
        // target 800, gain 250: all sold is 200 over, 200 x 250 / 1000 = 50
        // permille, so 100 + 5 = 105
        assert_eq!(price_step(100, 1000, &p), 105);
        // 642 sold: 158 under, 158 x 250 / 1000 = 39 permille (39.5 cut),
        // 100 x 39 / 1000 = 3 coins (3.9 cut), so 97
        assert_eq!(price_step(100, 642, &p), 97);
        // on the target: held
        assert_eq!(price_step(100, 800, &p), 100);
        // nothing sold: 800 x 250 / 1000 = 200, held to the largest step, 50
        assert_eq!(price_step(100, 0, &p), 95);
        // 840 sold: 10 permille of 100 is one coin up
        assert_eq!(price_step(100, 840, &p), 101);
        // 10 permille of 10 is no coin; a move is at least one
        assert_eq!(price_step(10, 840, &p), 11);
    }

    #[test]
    fn a_circle_makes_what_it_expects_to_sell() {
        let mut w = World::new(small(), 2, true);
        // last week 30 of its own units sold, and 6 are left on the shelf:
        // 30 x 1.2 + 10 - 6 = 40
        w.moved[0] = 30;
        w.own[0] = 6;
        w.cash[0] = 100_000;
        w.step();
        let made: Vec<i64> = w
            .txs
            .back()
            .unwrap()
            .iter()
            .filter(|t| t.kind == Kind::Production && t.from == 0)
            .map(|t| t.units)
            .collect();
        assert_eq!(made, vec![40]);
        // with planning off it makes the full 80
        let mut p = small();
        p.plan_output = false;
        p.output_by_skill = false;
        let mut w = World::new(p, 2, true);
        w.moved[0] = 30;
        w.own[0] = 6;
        w.cash[0] = 100_000;
        w.step();
        let made: i64 = w
            .txs
            .back()
            .unwrap()
            .iter()
            .filter(|t| t.kind == Kind::Production && t.from == 0)
            .map(|t| t.units)
            .sum();
        assert_eq!(made, 80);
    }

    #[test]
    fn units_moved_count_own_product_sold_to_customers_and_circles() {
        let mut w = World::new(small(), 9, true);
        for _ in 0..3 {
            w.step();
        }
        let mut sold = vec![0i64; 512];
        for t in w.txs.back().unwrap() {
            match t.kind {
                Kind::Required | Kind::Optional => sold[t.to as usize] += t.units,
                Kind::Outside if t.source == t.to => sold[t.to as usize] += t.units,
                _ => {}
            }
        }
        assert!(sold.iter().sum::<i64>() > 0);
        assert_eq!(w.moved, sold);
    }

    #[test]
    fn customers_spend_what_a_sold_out_offer_cannot_take() {
        // two circles alike in every way the customers weigh; one has 5
        // units, the other plenty. Each is offered half the budget, 32,000.
        let setup = |rounds: i64| {
            let mut p = small();
            p.market_rounds = rounds;
            let mut w = World::new(p, 4, true);
            for c in 0..2 {
                w.quality[c] = 1000;
                w.variant[c] = w.taste[0];
                w.price[c] = 100;
            }
            w.own[0] = 5;
            w.own[1] = 10_000;
            let mut t = Totals::default();
            w.outside_market(0, 0, &mut Vec::new(), &mut t);
            (t.outside_in, w.sold[0], w.sold[1])
        };
        // no further rounds: 5 x 100 + 32,000, and 31,500 unspent
        assert_eq!(setup(0), (32_500, 5, 320));
        // one more round: the 31,500 goes to the circle with stock, 315 more
        assert_eq!(setup(3), (64_000, 5, 635));
    }

    #[test]
    fn a_required_purchase_is_a_private_size_around_the_average() {
        let mut p = small();
        p.required_spread = 0;
        let w = World::new(p, 3, true);
        assert_eq!(w.required_size(5, 0, 1), 10);
        // spread 8: every size from 10 - 8 = 2 to 10 + 8 = 18, the same for
        // the same buyer, seller and week, and about 10 on average
        let w = World::new(small(), 3, true);
        let mut sizes = Vec::new();
        for week in 0..20 {
            for (b, s) in [(0, 1), (1, 0), (0, 2), (5, 7)] {
                let q = w.required_size(week, b, s);
                assert!((2..=18).contains(&q), "{q}");
                assert_eq!(q, w.required_size(week, b, s));
                sizes.push(q);
            }
        }
        let mean = sizes.iter().sum::<i64>() * 10 / sizes.len() as i64;
        assert!((80..=120).contains(&mean), "mean x 10 = {mean}");
        sizes.sort();
        sizes.dedup();
        assert!(sizes.len() >= 10, "{} sizes", sizes.len());
    }

    #[test]
    fn customers_feel_quality_more_than_in_proportion() {
        // 1,500 cubed over 1,000 squared: 3,375, so half again as good is
        // liked 3.4 times as much
        assert_eq!(felt_quality(1500, 3), 3375);
        assert_eq!(felt_quality(1000, 3), 1000);
        assert_eq!(felt_quality(800, 3), 512);
        assert_eq!(felt_quality(1200, 1), 1200);
    }

    #[test]
    fn skill_sets_how_much_a_circle_can_make() {
        let mut w = World::new(small(), 3, true);
        // 80 x 1,250 / 1,000 = 100; 80 x 700 / 1,000 = 56
        w.quality[0] = 1250;
        w.quality[1] = 700;
        assert_eq!((w.capacity(0), w.capacity(1)), (100, 56));
        w.params.output_by_skill = false;
        assert_eq!((w.capacity(0), w.capacity(1)), (80, 80));
    }

    #[test]
    fn a_better_product_lends_more_visibility() {
        let mut w = World::new(small(), 7, true);
        // source 1 on the cube's taste at quality 1,000: appeal 1,000, so
        // 150 x 1,000 / 1,000 = 150 more
        for (c, q) in [(1, 1000), (2, 1200)] {
            w.quality[c] = q;
            w.variant[c] = w.taste[0];
        }
        add_lot(&mut w.lots[0], 1, 5);
        assert_eq!(w.visibility_now(0), 1150);
        // source 2 at quality 1,200 is felt as 1,728: 150 x 1,728 / 1,000 = 259
        add_lot(&mut w.lots[0], 2, 5);
        assert_eq!(w.visibility_now(0), 1000 + 150 + 259);
    }

    #[test]
    fn a_dri_buys_the_best_linked_product_for_visibility() {
        let mut w = World::new(small(), 8, true);
        w.links = w.layout().links(0);
        // before any market every margin is below 0, so the only purchase
        // is for visibility: 5 units of the partner customers like best.
        // Every partner is made plain (quality 800) except circle 2, made
        // the best (quality 1,500 on the cube's taste).
        for n in w.partners(0) {
            w.quality[n as usize] = 800;
        }
        w.quality[2] = 1500;
        w.variant[2] = w.taste[0];
        let best = 2;
        w.own = vec![50; 512];
        let mut t = Totals::default();
        w.optional_purchases(0, 0, &mut Vec::new(), &mut t);
        assert_eq!(t.optional_count, 1);
        assert_eq!(
            w.lots[0],
            vec![Lot {
                source: best,
                units: 5
            }]
        );
        // holding some already, it buys none the next week
        w.optional_purchases(1, 0, &mut Vec::new(), &mut t);
        assert_eq!(t.optional_count, 1);
    }

    #[test]
    fn a_skilled_dri_slips_less() {
        let p = small();
        // skill 600: 30 x 800 / 800 = 30 permille; skill 1000: 30 x 400 / 800 = 15
        assert_eq!(slip_size(600, &p), 30);
        assert_eq!(slip_size(1000, &p), 15);
        assert_eq!(slip_size(1500, &p), 0);
    }

    #[test]
    fn a_buyer_short_of_cash_violates_and_nothing_moves() {
        let mut p = small();
        p.required_spread = 0;
        let mut w = World::new(p, 1, true);
        w.links = w.layout().links(0);
        w.own[1] = 50;
        w.reference[0] = 100;
        // 10 units at 100 = 1,000; the buyer has 999
        w.cash[0] = 999;
        let before = (w.cash[0], w.cash[1], w.own[1]);
        let mut txs = Vec::new();
        let mut t = Totals::default();
        let c = w.required_purchase(0, 0, 1, &mut txs, &mut t);
        assert_eq!(c.status, Status::Violated);
        assert_eq!((w.cash[0], w.cash[1], w.own[1]), before);
        assert_eq!(t.violated, 1);
        // with 1,000 it is discharged: 1,000 moves, 10 units become a lot
        w.cash[0] = 1000;
        let c = w.required_purchase(0, 0, 1, &mut txs, &mut t);
        assert_eq!(c.status, Status::Discharged);
        assert_eq!((w.cash[0], w.cash[1] - before.1, w.own[1]), (0, 1000, 40));
        assert_eq!(w.lots[0], vec![Lot { source: 1, units: 10 }]);
    }

    #[test]
    fn a_seller_short_of_stock_sells_what_it_has() {
        let mut p = small();
        p.required_spread = 0;
        let mut w = World::new(p, 1, true);
        w.own[1] = 4;
        w.reference[0] = 100;
        let mut t = Totals::default();
        let c = w.required_purchase(0, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!(c.status, Status::Short);
        assert_eq!(w.own[1], 0);
        assert_eq!(w.cash[1], 8_000 + 400);
    }

    /// A world where buyer 0 owes seller 1 exactly 10 units at 100 and
    /// has 999, one coin short.
    #[test]
    fn a_frozen_schedule_keeps_week_zeros_contacts() {
        let mut p = small();
        p.schedule = 1;
        let w = World::new(p, 1, false);
        // week 5 would rotate to corner 5 and cube 5; frozen keeps week 0's
        assert_eq!(w.schedule_links(5), w.layout().links(0));
        assert_ne!(w.schedule_links(5), w.layout().links(5));
    }

    #[test]
    fn a_random_schedule_keeps_the_link_counts_and_replays() {
        let mut p = small();
        p.schedule = 2;
        let w = World::new(p, 7, false);
        let a = w.schedule_links(3);
        // 768 cube edges, 64 ring links and 12 top links, as published
        assert_eq!(a.len(), 844);
        assert_eq!(
            a.iter()
                .filter(|l| l.kind == crate::layout::LinkKind::Cube)
                .count(),
            768
        );
        assert_eq!(a, w.schedule_links(3));
        assert_ne!(a, w.schedule_links(4));
        // contacts no longer share one corner: some ring link joins two
        // circles on different corners
        assert!(a
            .iter()
            .any(|l| l.kind == crate::layout::LinkKind::Ring && l.a % 8 != l.b % 8));
    }

    #[test]
    fn link_activation_drops_links_and_their_purchases() {
        let mut p = small();
        p.link_activation = 0;
        let mut w = World::new(p, 1, false);
        w.step();
        assert_eq!(w.scheduled.len(), 844);
        assert!(w.links.is_empty());
        assert_eq!(w.totals[0].required_money, 0);
        assert!(w.commitments.is_empty());
        let mut p = small();
        p.link_activation = 500;
        let mut w = World::new(p, 1, false);
        w.step();
        // a kept link is a scheduled one, in schedule order
        let mut it = w.scheduled.iter();
        assert!(w.links.iter().all(|k| it.any(|s| s == k)));
        assert!(!w.links.is_empty() && w.links.len() < 844);
        let mut w = World::new(small(), 1, false);
        w.step();
        assert_eq!(w.links, w.scheduled);
    }

    fn short_buyer(p: Params) -> World {
        let mut p = p;
        p.required_spread = 0;
        let mut w = World::new(p, 1, true);
        w.own[1] = 50;
        w.reference[0] = 100;
        w.cash[0] = 999;
        w
    }

    #[test]
    fn a_violated_commitment_carries_over_once() {
        let mut p = small();
        p.carry_over = true;
        let mut w = short_buyer(p);
        let mut t = Totals::default();
        let c = w.required_purchase(0, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!(c.status, Status::Violated);
        assert_eq!(w.backlog.get(&(0, 1)), Some(&10));
        // A second violation owes 20, but at most one purchase (10) carries.
        let c = w.required_purchase(1, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!((c.status, c.units), (Status::Violated, 20));
        assert_eq!(w.backlog.get(&(0, 1)), Some(&10));
        // With cash it buys 10 + 10 = 20 units for 2,000 and owes nothing.
        w.cash[0] = 2_000;
        let c = w.required_purchase(2, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!((c.status, c.units), (Status::Discharged, 20));
        assert_eq!((w.cash[0], w.own[1]), (0, 30));
        assert_eq!(w.backlog.get(&(0, 1)), None);
        // Without the rule a violation leaves nothing owed.
        let mut w = short_buyer(small());
        w.required_purchase(0, 0, 1, &mut Vec::new(), &mut t);
        assert!(w.backlog.is_empty());
    }

    #[test]
    fn a_buyer_that_cannot_pay_delegates_to_the_richest_cube_neighbour() {
        let mut p = small();
        p.delegate = true;
        let mut w = short_buyer(p);
        // Corner 0's neighbours are 1, 2 and 4; 1 is the seller. Circle 2
        // holds 1,999, under twice the 1,000 owed; circle 4 holds 5,000.
        w.cash[2] = 1_999;
        w.cash[4] = 5_000;
        let mut t = Totals::default();
        let c = w.required_purchase(0, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!((c.status, c.payer), (Status::Delegated, 4));
        assert_eq!((w.cash[0], w.cash[4], w.cash[1]), (999, 4_000, 9_000));
        assert_eq!(w.lots[4], vec![Lot { source: 1, units: 10 }]);
        assert_eq!(
            w.flows.last().map(|f| (f.buyer, f.seller, f.amount)),
            Some((4, 1, 1_000))
        );
        assert_eq!(t.delegated, 1);
        // With no neighbour holding 2,000 it is violated.
        w.cash[4] = 1_999;
        let c = w.required_purchase(1, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!((c.status, c.payer), (Status::Violated, 0));
    }

    #[test]
    fn a_seller_releases_a_buyer_that_kept_its_last_four_commitments() {
        let mut p = small();
        p.release = true;
        p.carry_over = true;
        let mut w = short_buyer(p);
        let mut t = Totals::default();
        // Three kept commitments are not enough: violated, record back to 0.
        w.kept.insert((0, 1), 3);
        let c = w.required_purchase(0, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!(c.status, Status::Violated);
        assert_eq!(w.kept.get(&(0, 1)), Some(&0));
        // Four are: the seller (8,000, at least 4 x 1,000) lets it off,
        // nothing moves, nothing carries and the record starts again.
        w.backlog.clear();
        w.kept.insert((0, 1), 4);
        let before = (w.cash[0], w.cash[1], w.own[1]);
        let c = w.required_purchase(1, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!(c.status, Status::Released);
        assert_eq!((w.cash[0], w.cash[1], w.own[1]), before);
        assert!(w.backlog.is_empty());
        assert_eq!(w.kept.get(&(0, 1)), Some(&0));
        assert_eq!(t.released, 1);
        // A seller holding 3,999 cannot afford to.
        w.kept.insert((0, 1), 4);
        w.cash[1] = 3_999;
        let c = w.required_purchase(2, 0, 1, &mut Vec::new(), &mut t);
        assert_eq!(c.status, Status::Violated);
    }

    #[test]
    fn a_kept_commitment_adds_to_the_record() {
        let mut w = short_buyer(small());
        w.cash[0] = 1_000;
        w.required_purchase(0, 0, 1, &mut Vec::new(), &mut Totals::default());
        assert_eq!(w.kept.get(&(0, 1)), Some(&1));
    }

    #[test]
    fn a_week_makes_one_commitment_per_key_and_1688_in_all() {
        let mut w = World::new(small(), 3, true);
        w.step();
        assert_eq!(w.commitments.len(), 1688);
        let mut keys: Vec<(u32, u32, u32)> = w
            .commitments
            .iter()
            .map(|c| (c.week, c.buyer, c.seller))
            .collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), 1688);
    }

    #[test]
    fn the_outside_budget_is_never_overspent() {
        let mut w = World::new(small(), 4, true);
        for _ in 0..30 {
            w.step();
            let t = w.totals.last().unwrap();
            assert!(t.outside_in <= 64_000 * 64, "{}", t.outside_in);
            assert!(t.outside_in > 0);
        }
    }

    #[test]
    fn with_ample_stock_a_cube_spends_its_budget_and_no_more() {
        let mut w = World::new(small(), 4, true);
        for c in 0..8 {
            w.own[c] = 10_000;
        }
        let mut txs = Vec::new();
        let mut t = Totals::default();
        w.outside_market(0, 0, &mut txs, &mut t);
        let spent: i64 = txs.iter().map(|x| x.amount).sum();
        // each of the 8 offers loses less than one price (100) to rounding
        assert!(spent <= 64_000 && spent > 64_000 - 8 * 100, "{spent}");
        assert_eq!(spent, t.outside_in);
        assert_eq!(w.money_in, spent);
    }

    #[test]
    fn the_ledger_identity_holds_every_week() {
        let mut w = World::new(small(), 5, true);
        assert!(w.ledger_holds());
        for _ in 0..104 {
            w.step();
            assert!(w.ledger_holds(), "week {}", w.week);
        }
    }

    #[test]
    fn pay_and_spoilage_worked_by_hand_for_one_circle() {
        let mut p = small();
        p.output = 0;
        let mut w = World::new(p, 6, false);
        // share_up(1000, 100) = 100 units spoil; share_up(9, 100) = 1
        assert_eq!(share_up(1000, 100), 100);
        assert_eq!(share_up(9, 100), 1);
        assert_eq!(share_up(0, 100), 0);
        // pay: a tenth of 20,000 = 2,000 over 8 people = 250 each
        w.cash = vec![0; 512];
        w.cash[0] = 20_000;
        w.step();
        assert_eq!(w.paid_last[0], 250);
        // each then consumes a tenth of 250, rounded up: 25
        assert_eq!(w.savings[0], 225);
    }

    #[test]
    fn reselling_raises_visibility() {
        let mut p = small();
        p.visibility_appeal = false;
        let mut w = World::new(p, 7, true);
        assert_eq!(w.visibility_now(0), 1000);
        add_lot(&mut w.lots[0], 1, 5);
        assert_eq!(w.visibility_now(0), 1150);
        add_lot(&mut w.lots[0], 2, 5);
        add_lot(&mut w.lots[0], 3, 5);
        add_lot(&mut w.lots[0], 4, 5);
        // four sources, counted up to three: 1000 + 3 x 150
        assert_eq!(w.visibility_now(0), 1450);
    }

    #[test]
    fn no_optional_purchase_without_a_positive_margin() {
        let mut p = small();
        p.visibility_units = 0;
        let mut w = World::new(p, 8, true);
        w.links = w.layout().links(0);
        // before any market, sell-through is 0, so every margin is below 0
        for n in w.partners(0) {
            assert!(w.resale_margin(0, n) <= 0);
        }
        let mut t = Totals::default();
        w.own = vec![50; 512];
        w.optional_purchases(0, 0, &mut Vec::new(), &mut t);
        assert_eq!(t.optional_count, 0);
    }

    #[test]
    fn founders_have_raised_skill_and_the_control_does_not() {
        let mut p = small();
        p.founders = 9;
        let with = World::new(p.clone(), 11, false);
        p.founders_strength = 0;
        let without = World::new(p, 11, false);
        // the same seed: each founder's skill is the control's x 1.4, everyone else's equal
        for person in 0..4096 {
            if person / 8 == 9 {
                assert_eq!(with.skill[person], without.skill[person] * 1400 / 1000);
            } else {
                assert_eq!(with.skill[person], without.skill[person]);
            }
        }
    }

    #[test]
    fn the_list_of_movements_holds_no_fee_or_commission() {
        let keys: Vec<&str> = Kind::ALL.iter().map(|k| k.key()).collect();
        assert_eq!(
            keys,
            [
                "required",
                "optional",
                "outside",
                "production",
                "pay",
                "consumption"
            ]
        );
    }
}
