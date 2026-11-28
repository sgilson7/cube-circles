//! The outside observer (CC-10, idea 3). A game mechanic about what can be
//! inferred on a network from totals, never a model of a real-world way of
//! hiding money (rule 27).
//!
//! The observer sees each circle's weekly totals paid to and received from
//! other circles, and the week's public links. It rebuilds each directed
//! link's flow by sharing a circle's payments among its partners in
//! proportion to what each partner received. Ledgers the visitor opens show
//! that circle's links exactly; the rest is shared out again.
//!
//! Two scores, permille: 1000 - 500 x (total error) / (total true flow), so
//! 1000 is every coin placed right and 0 is every coin misplaced.
//! - `score`: all inter-circle money.
//! - `optional_score`: only optional resale. The observer knows the rule for
//!   required purchases and the posted reference prices, takes the expected
//!   required amount off each total, and places what is left. This is the
//!   brief's claim that required purchases hide the flows, measured.

use std::collections::BTreeMap;

use crate::econ::Flow;
use crate::layout::Link;

/// One directed link's estimate beside its true flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub buyer: u32,
    pub seller: u32,
    pub estimate: i64,
    pub truth: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Reading {
    pub score: i64,
    pub optional_score: i64,
    pub total: i64,
    pub optional_total: i64,
    /// Every directed link with a true or estimated flow, all money.
    pub placed: Vec<Placed>,
}

type Pair = (u32, u32);

/// Both directions of every link, once each.
pub fn directed_pairs(links: &[Link]) -> Vec<Pair> {
    let mut out: Vec<Pair> = links.iter().flat_map(|l| [(l.a, l.b), (l.b, l.a)]).collect();
    out.sort();
    out.dedup();
    out
}

/// Shares each circle's payments over its partners in proportion to what
/// they received, after taking out the flows on opened ledgers, which are
/// known exactly.
pub fn allocate(
    pairs: &[Pair],
    paid: &BTreeMap<u32, i64>,
    received: &BTreeMap<u32, i64>,
    truth: &BTreeMap<Pair, i64>,
    opened: &[u32],
) -> BTreeMap<Pair, i64> {
    let is_open = |c: u32| opened.contains(&c);
    let mut rest_paid = paid.clone();
    let mut rest_recv = received.clone();
    let mut out = BTreeMap::new();
    for &(a, b) in pairs {
        if is_open(a) || is_open(b) {
            let f = truth.get(&(a, b)).copied().unwrap_or(0);
            out.insert((a, b), f);
            *rest_paid.entry(a).or_insert(0) -= f;
            *rest_recv.entry(b).or_insert(0) -= f;
        }
    }
    let rp = |c: u32| rest_paid.get(&c).copied().unwrap_or(0).max(0);
    let rr = |c: u32| rest_recv.get(&c).copied().unwrap_or(0).max(0);
    let mut denom: BTreeMap<u32, i64> = BTreeMap::new();
    for &(a, b) in pairs {
        if !(is_open(a) || is_open(b)) {
            *denom.entry(a).or_insert(0) += rr(b);
        }
    }
    for &(a, b) in pairs {
        if !(is_open(a) || is_open(b)) {
            let d = denom.get(&a).copied().unwrap_or(0);
            let e = if d > 0 { rp(a) * rr(b) / d } else { 0 };
            out.insert((a, b), e);
        }
    }
    out
}

/// 1000 - 500 x sum |estimate - truth| / sum truth; 1000 when there is no
/// flow at all.
pub fn score(pairs: &[Pair], estimate: &BTreeMap<Pair, i64>, truth: &BTreeMap<Pair, i64>) -> i64 {
    let mut err = 0i64;
    let mut total = 0i64;
    for p in pairs {
        let f = truth.get(p).copied().unwrap_or(0);
        let e = estimate.get(p).copied().unwrap_or(0);
        err += (e - f).abs();
        total += f;
    }
    if total == 0 {
        1000
    } else {
        (1000 - 500 * err / total).max(0)
    }
}

fn totals(pairs: &[Pair], m: &BTreeMap<Pair, i64>) -> (BTreeMap<u32, i64>, BTreeMap<u32, i64>) {
    let mut paid = BTreeMap::new();
    let mut recv = BTreeMap::new();
    for &(a, b) in pairs {
        let f = m.get(&(a, b)).copied().unwrap_or(0);
        *paid.entry(a).or_insert(0) += f;
        *recv.entry(b).or_insert(0) += f;
    }
    (paid, recv)
}

/// One week's reading. `expected` gives the required amount the observer
/// expects on a directed link (buyer, seller): 0 when required purchases are
/// off.
pub fn read(links: &[Link], flows: &[Flow], opened: &[u32], expected: &dyn Fn(u32, u32) -> i64) -> Reading {
    let pairs = directed_pairs(links);
    let mut truth: BTreeMap<Pair, i64> = BTreeMap::new();
    let mut opt_truth: BTreeMap<Pair, i64> = BTreeMap::new();
    for f in flows {
        *truth.entry((f.buyer, f.seller)).or_insert(0) += f.amount;
        if !f.required {
            *opt_truth.entry((f.buyer, f.seller)).or_insert(0) += f.amount;
        }
    }
    let (paid, recv) = totals(&pairs, &truth);
    let estimate = allocate(&pairs, &paid, &recv, &truth, opened);

    let mut exp_paid: BTreeMap<u32, i64> = BTreeMap::new();
    let mut exp_recv: BTreeMap<u32, i64> = BTreeMap::new();
    for &(a, b) in &pairs {
        let e = expected(a, b);
        *exp_paid.entry(a).or_insert(0) += e;
        *exp_recv.entry(b).or_insert(0) += e;
    }
    let left = |m: &BTreeMap<u32, i64>, e: &BTreeMap<u32, i64>| -> BTreeMap<u32, i64> {
        m.iter()
            .map(|(&c, &v)| (c, (v - e.get(&c).copied().unwrap_or(0)).max(0)))
            .collect()
    };
    let opt_estimate = allocate(
        &pairs,
        &left(&paid, &exp_paid),
        &left(&recv, &exp_recv),
        &opt_truth,
        opened,
    );

    let placed = pairs
        .iter()
        .map(|&(a, b)| Placed {
            buyer: a,
            seller: b,
            estimate: estimate.get(&(a, b)).copied().unwrap_or(0),
            truth: truth.get(&(a, b)).copied().unwrap_or(0),
        })
        .filter(|p| p.estimate != 0 || p.truth != 0)
        .collect();
    Reading {
        score: score(&pairs, &estimate, &truth),
        optional_score: score(&pairs, &opt_estimate, &opt_truth),
        total: truth.values().sum(),
        optional_total: opt_truth.values().sum(),
        placed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::LinkKind;

    fn link(a: u32, b: u32) -> Link {
        Link {
            a,
            b,
            kind: LinkKind::Cube,
        }
    }
    fn flow(buyer: u32, seller: u32, amount: i64, required: bool) -> Flow {
        Flow {
            buyer,
            seller,
            amount,
            required,
        }
    }

    // A hand-made star: circle 0 linked to 1 and 2. Circle 0 pays 1 300 and
    // 2 100; nobody else pays. The observer sees 0 paid 400, 1 received
    // 300, 2 received 100, so it shares 400 as 400 x 300/400 = 300 and
    // 400 x 100/400 = 100: exact.
    #[test]
    fn a_lone_payer_is_placed_exactly() {
        let links = [link(0, 1), link(0, 2)];
        let flows = [flow(0, 1, 300, false), flow(0, 2, 100, false)];
        let r = read(&links, &flows, &[], &|_, _| 0);
        assert_eq!(r.score, 1000);
        assert_eq!(r.total, 400);
    }

    // A path 0 - 1 - 2. 0 pays 1 100; 2 pays 1 100; 1 pays 0 100.
    // Seen: paid 0=100, 1=100, 2=100; received 0=100, 1=200, 2=0.
    // Circle 1's partners are 0 (received 100) and 2 (received 0), so 1's
    // 100 all goes to 0: right. 0 and 2 each have one partner: right.
    // Then make 1 pay 2 instead: received 0=0, 2=100, and 1's partners
    // are 0 (0) and 2 (100): still right. Now 1 pays 0 50 and 2 50:
    // received 0=50, 1=200, 2=50, shared 50 and 50: right again.
    #[test]
    fn proportional_rebuild_worked_by_hand_on_a_path() {
        let links = [link(0, 1), link(1, 2)];
        let r = read(
            &links,
            &[
                flow(0, 1, 100, false),
                flow(2, 1, 100, false),
                flow(1, 0, 100, false),
            ],
            &[],
            &|_, _| 0,
        );
        assert_eq!(r.score, 1000);
        let r = read(
            &links,
            &[
                flow(0, 1, 100, false),
                flow(2, 1, 100, false),
                flow(1, 0, 50, false),
                flow(1, 2, 50, false),
            ],
            &[],
            &|_, _| 0,
        );
        assert_eq!(r.score, 1000);
    }

    // A triangle where the totals mislead: 0 pays 1 100, 1 pays 2 100,
    // 2 pays 0 100 (a cycle). Every circle paid 100 and received 100.
    // Each shares its 100 over two partners who each received 100: 50 and
    // 50 on all six directed links. True: 100 on three, 0 on three.
    // Error = 3 x 50 + 3 x 50 = 300 over a true total of 300:
    // score = 1000 - 500 x 300 / 300 = 500.
    #[test]
    fn a_cycle_fools_the_observer_by_half() {
        let links = [link(0, 1), link(1, 2), link(2, 0)];
        let flows = [
            flow(0, 1, 100, false),
            flow(1, 2, 100, false),
            flow(2, 0, 100, false),
        ];
        let r = read(&links, &flows, &[], &|_, _| 0);
        assert_eq!(r.score, 500);
        // opening circle 0's ledger shows 0->1, 2->0 and the zeros 1->0,
        // 0->2. Left: 1 paid 100 (all of it to 2 or 0; 0 is opened, so it
        // is known as 0): 1->2 gets 100. 2's remaining payments: 0. Exact.
        let r = read(&links, &flows, &[0], &|_, _| 0);
        assert_eq!(r.score, 1000);
    }

    #[test]
    fn opening_every_ledger_scores_1000() {
        let links = [link(0, 1), link(1, 2), link(2, 0)];
        let flows = [
            flow(0, 1, 70, true),
            flow(1, 2, 20, false),
            flow(2, 0, 90, false),
            flow(0, 2, 5, false),
        ];
        let r = read(&links, &flows, &[0, 1, 2], &|_, _| 0);
        assert_eq!(r.score, 1000);
        assert_eq!(r.optional_score, 1000);
    }

    // The optional score takes the expected required amounts off the
    // totals. Star 0 - {1, 2}: required 100 each way on both links; 0 also
    // buys 40 optional from 2. Seen totals: 0 paid 240, received 200;
    // 1 paid 100, received 100; 2 paid 100, received 140. Expected
    // required: 100 on each of the four directed links, so after taking it
    // off: 0 paid 40; 2 received 40; the rest 0. 0's partners: 1 (0) and
    // 2 (40): the 40 goes to 2. Exact.
    #[test]
    fn the_observer_takes_off_the_expected_required_amounts() {
        let links = [link(0, 1), link(0, 2)];
        let flows = [
            flow(0, 1, 100, true),
            flow(1, 0, 100, true),
            flow(0, 2, 100, true),
            flow(2, 0, 100, true),
            flow(0, 2, 40, false),
        ];
        let r = read(&links, &flows, &[], &|_, _| 100);
        assert_eq!(r.optional_score, 1000);
        assert_eq!(r.optional_total, 40);
        // if a required purchase was violated (1 never paid 0), the
        // observer still expects it: 1's paid total is 0, 0's received is
        // 100, so after taking off 200 expected, 0 received 0 (floor). 0's
        // 40 still goes to 2, so the optional score holds; the total score
        // still places 0->1 and 0->2 by 1 and 2's receipts.
        let flows2 = [
            flow(0, 1, 100, true),
            flow(0, 2, 100, true),
            flow(2, 0, 100, true),
            flow(0, 2, 40, false),
        ];
        let r = read(&links, &flows2, &[], &|_, _| 100);
        assert_eq!(r.optional_score, 1000);
    }

    #[test]
    fn no_flow_scores_1000() {
        let r = read(&[link(0, 1)], &[], &[], &|_, _| 0);
        assert_eq!((r.score, r.optional_score), (1000, 1000));
    }
}
