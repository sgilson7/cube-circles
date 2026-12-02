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
//!
//! Traceability of optional resale (T4), from the observer's estimate of
//! where each buyer's resale money went:
//! - `attribution`: the share of resale money paid to the partner the
//!   observer would name as each buyer's seller, its best guess. Möser et al.
//!   score a guessing rule on Monero the same way, by how often its guess is
//!   right ("An Empirical Analysis of Traceability in the Monero
//!   Blockchain", PoPETs 2018). `chance` is the same for a guess at random.
//! - `bits` and `max_bits`: the entropy of the observer's estimate over each
//!   buyer's partners, and its largest possible value, log2 of the number
//!   of partners, in thousandths of a bit, weighted by resale money. The
//!   entropy is Serjantov and Danezis's effective anonymity set size ("Towards
//!   an Information Theoretic Metric for Anonymity", PET 2002); bits over
//!   max_bits is Díaz et al.'s degree of anonymity ("Towards Measuring
//!   Anonymity", PET 2002), `anonymity` in permille. It measures the
//!   observer's uncertainty, not whether it is right.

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
    /// Permille of resale money on the observer's best guess per buyer.
    pub attribution: i64,
    /// Permille of resale money a guess at random would place right.
    pub chance: i64,
    /// Thousandths of a bit of the observer's uncertainty, and its most.
    pub bits: i64,
    pub max_bits: i64,
    /// Degree of anonymity, permille: bits over max_bits.
    pub anonymity: i64,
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

/// log2 of `x`, in thousandths, for x of 1 or more (0 below that). Whole
/// part from the highest bit; twenty fractional bits by repeated squaring.
pub fn log2_milli(x: i64) -> i64 {
    if x < 1 {
        return 0;
    }
    let n = 63 - x.leading_zeros() as i64;
    // m holds x / 2^n in [1, 2), scaled by 2^62
    let mut m: u128 = (x as u128) << (62 - n);
    let mut frac: i64 = 0;
    for _ in 0..20 {
        m = (m * m) >> 62;
        frac <<= 1;
        if m >= 1u128 << 63 {
            m >>= 1;
            frac |= 1;
        }
    }
    n * 1000 + (frac * 1000 + (1 << 19)) / (1 << 20)
}

/// The entropy of a distribution given as whole weights, in thousandths of a
/// bit: log2(T) - sum w log2(w) / T. Uniform when every weight is 0.
pub fn entropy_milli(weights: &[i64]) -> i64 {
    let total: i64 = weights.iter().map(|&w| w.max(0)).sum();
    if total == 0 {
        return log2_milli(weights.len() as i64);
    }
    let sum: i128 = weights
        .iter()
        .filter(|&&w| w > 0)
        .map(|&w| w as i128 * log2_milli(w) as i128)
        .sum();
    (log2_milli(total) - (sum / total as i128) as i64).max(0)
}

/// (attribution, chance, bits, max_bits, anonymity) for the resale money in
/// `truth` against the observer's `estimate`.
pub fn traceability(
    pairs: &[Pair],
    estimate: &BTreeMap<Pair, i64>,
    truth: &BTreeMap<Pair, i64>,
) -> (i64, i64, i64, i64, i64) {
    let mut by_buyer: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &(a, b) in pairs {
        by_buyer.entry(a).or_default().push(b);
    }
    let get = |m: &BTreeMap<Pair, i64>, a: u32, b: u32| m.get(&(a, b)).copied().unwrap_or(0);
    let (mut total, mut right, mut chance) = (0i64, 0i64, 0i64);
    let (mut bits, mut max_bits) = (0i128, 0i128);
    for (&a, sellers) in &by_buyer {
        let paid: i64 = sellers.iter().map(|&b| get(truth, a, b)).sum();
        if paid <= 0 {
            continue;
        }
        let n = sellers.len() as i64;
        let est: Vec<i64> = sellers.iter().map(|&b| get(estimate, a, b).max(0)).collect();
        // the best guess: the largest estimate, the lowest number on a tie
        let mut guess = 0;
        for i in 1..sellers.len() {
            if est[i] > est[guess] || (est[i] == est[guess] && sellers[i] < sellers[guess]) {
                guess = i;
            }
        }
        total += paid;
        right += get(truth, a, sellers[guess]);
        chance += paid / n;
        bits += paid as i128 * entropy_milli(&est) as i128;
        max_bits += paid as i128 * log2_milli(n) as i128;
    }
    if total == 0 {
        return (0, 0, 0, 0, 0);
    }
    let anonymity = if max_bits == 0 {
        0
    } else {
        (bits * 1000 / max_bits) as i64
    };
    (
        right * 1000 / total,
        chance * 1000 / total,
        (bits / total as i128) as i64,
        (max_bits / total as i128) as i64,
        anonymity,
    )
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
///
/// Money off the week's links (a delegated purchase, T9) counts in each
/// circle's totals and in the scores, and the observer, which knows only
/// the links, places none of it there: it is misplaced in full, unless an
/// opened ledger shows it. Under the published rules every flow is on a
/// link, so these readings equal the earlier ones (R2.35).
pub fn read(links: &[Link], flows: &[Flow], opened: &[u32], expected: &dyn Fn(u32, u32) -> i64) -> Reading {
    let linked = directed_pairs(links);
    let mut truth: BTreeMap<Pair, i64> = BTreeMap::new();
    let mut opt_truth: BTreeMap<Pair, i64> = BTreeMap::new();
    for f in flows {
        *truth.entry((f.buyer, f.seller)).or_insert(0) += f.amount;
        if !f.required {
            *opt_truth.entry((f.buyer, f.seller)).or_insert(0) += f.amount;
        }
    }
    let off_link = |p: &Pair| linked.binary_search(p).is_err();
    // The observer places money on the links, and on an off-link pair only
    // when an opened ledger shows it.
    let mut pairs = linked.clone();
    pairs.extend(
        truth
            .keys()
            .filter(|p| off_link(p) && (opened.contains(&p.0) || opened.contains(&p.1))),
    );
    pairs.sort();
    // Scored over every pair that carried money or was linked.
    let mut all = linked.clone();
    all.extend(truth.keys().filter(|p| off_link(p)));
    all.sort();
    let (paid, recv) = totals(&all, &truth);
    let estimate = allocate(&pairs, &paid, &recv, &truth, opened);

    let mut exp_paid: BTreeMap<u32, i64> = BTreeMap::new();
    let mut exp_recv: BTreeMap<u32, i64> = BTreeMap::new();
    for &(a, b) in &linked {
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

    let placed = all
        .iter()
        .map(|&(a, b)| Placed {
            buyer: a,
            seller: b,
            estimate: estimate.get(&(a, b)).copied().unwrap_or(0),
            truth: truth.get(&(a, b)).copied().unwrap_or(0),
        })
        .filter(|p| p.estimate != 0 || p.truth != 0)
        .collect();
    let (attribution, chance, bits, max_bits, anonymity) = traceability(&linked, &opt_estimate, &opt_truth);
    Reading {
        score: score(&all, &estimate, &truth),
        optional_score: score(&all, &opt_estimate, &opt_truth),
        attribution,
        chance,
        bits,
        max_bits,
        anonymity,
        total: truth.values().sum(),
        optional_total: opt_truth.values().sum(),
        placed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn logarithms_and_entropy_worked_by_hand() {
        // log2 of powers of two is exact; log2(3) = 1.58496
        assert_eq!(log2_milli(1), 0);
        assert_eq!(log2_milli(8), 3000);
        assert_eq!(log2_milli(3), 1585);
        assert_eq!(log2_milli(1000), 9966);
        // a fair choice of 4 is 2 bits; certainty is 0
        assert_eq!(entropy_milli(&[5, 5, 5, 5]), 2000);
        assert_eq!(entropy_milli(&[0, 7, 0]), 0);
        // 3/4 and 1/4 is 0.8113 bits. In thousandths: log2 400 = 8,644,
        // log2 300 = 8,229, log2 100 = 6,644; (300 x 8,229 + 100 x 6,644) /
        // 400 = 7,832 (cut), and 8,644 - 7,832 = 812: a thousandth over, from
        // rounding each logarithm
        assert_eq!(entropy_milli(&[300, 100]), 812);
        // nothing known: uniform over 3, log2 3
        assert_eq!(entropy_milli(&[0, 0, 0]), 1585);
    }

    #[test]
    fn traceability_of_a_hand_made_star() {
        // circle 0 pays 1 300 and 2 100 in resale. An observer that
        // estimates 200 and 200 guesses circle 1 (a tie goes to the lower
        // number): right on 300 of 400 money, 750 permille. A guess at random
        // over 2 partners places half, 500. Its estimate is 1 bit of a
        // possible 1: degree 1000.
        let pairs = vec![(0, 1), (0, 2)];
        let truth: BTreeMap<Pair, i64> = [((0, 1), 300), ((0, 2), 100)].into_iter().collect();
        let even: BTreeMap<Pair, i64> = [((0, 1), 200), ((0, 2), 200)].into_iter().collect();
        assert_eq!(traceability(&pairs, &even, &truth), (750, 500, 1000, 1000, 1000));
        // an observer that knows the truth: the same guess, 812 of 1000
        // thousandths of a bit (see the entropy test)
        assert_eq!(traceability(&pairs, &truth, &truth), (750, 500, 812, 1000, 812));
        // one that guesses wrong, all on circle 2: 100 of 400 right, 0 bits
        let wrong: BTreeMap<Pair, i64> = [((0, 2), 400)].into_iter().collect();
        assert_eq!(traceability(&pairs, &wrong, &truth), (250, 500, 0, 1000, 0));
    }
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

    // Money off the links (T9). Links 0-1 and 0-2; circle 0 pays 1 300
    // on a link and 3 100 off the links, as a delegate would. Seen: 0 paid
    // 400; 1 received 300, 2 received 0, 3 received 100. The observer
    // shares 0's 400 over its partners 1 and 2 in proportion to 300 and 0:
    // 400 on 0-1, nothing on 0-2, nothing off the links. Error: 100 on 0-1
    // and 100 on 0-3, of 400; score 1000 - 500 x 200 / 400 = 750.
    #[test]
    fn money_off_the_links_counts_as_misplaced() {
        let links = [link(0, 1), link(0, 2)];
        let flows = [flow(0, 1, 300, true), flow(0, 3, 100, true)];
        let r = read(&links, &flows, &[], &|_, _| 0);
        assert_eq!(r.total, 400);
        assert_eq!(r.score, 750);
        let off = r.placed.iter().find(|p| (p.buyer, p.seller) == (0, 3)).unwrap();
        assert_eq!((off.estimate, off.truth), (0, 100));
        let on = r.placed.iter().find(|p| (p.buyer, p.seller) == (0, 1)).unwrap();
        assert_eq!((on.estimate, on.truth), (400, 300));
    }

    // The same week with circle 3's ledger opened: 0 to 3 is shown, 100.
    // What is left of 0's total, 300, goes to 1 (received 300) and 2
    // (received 0): 300 on 0-1. Every coin is placed right: 1000.
    #[test]
    fn an_opened_ledger_shows_its_money_off_the_links() {
        let links = [link(0, 1), link(0, 2)];
        let flows = [flow(0, 1, 300, true), flow(0, 3, 100, true)];
        let r = read(&links, &flows, &[3], &|_, _| 0);
        assert_eq!(r.score, 1000);
        let off = r.placed.iter().find(|p| (p.buyer, p.seller) == (0, 3)).unwrap();
        assert_eq!((off.estimate, off.truth), (100, 100));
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
