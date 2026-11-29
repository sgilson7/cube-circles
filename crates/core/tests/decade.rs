//! Long-run health over a decade (PLAN.md row 11, CC-12, CC-14): money and
//! goods stay below the bounds the core states, the economy neither runs
//! away nor freezes, and the same seed gives the same history. Each test is
//! broken once in tests/breaks.json and seen failing.

use tool_core::econ::{Params, World};
use tool_core::layout::Layout;

const WEEKS: u32 = 520;
const SEEDS: [u64; 3] = [1, 2, 3];

fn params() -> Params {
    Params::defaults(Layout { people: 8, cubes: 8 })
}

fn run(seed: u64, weeks: u32, mut each: impl FnMut(&World)) -> World {
    let mut w = World::new(params(), seed, false);
    for _ in 0..weeks {
        w.step();
        each(&w);
    }
    w
}

/// FNV-1a over the state that matters, so two histories can be compared.
fn state_hash(w: &World) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |v: i64| {
        for b in v.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    for v in w
        .cash
        .iter()
        .chain(&w.savings)
        .chain(&w.price)
        .chain(&w.own)
        .chain(&w.variant)
        .chain(&w.taste)
    {
        eat(*v);
    }
    h
}

#[test]
fn money_and_goods_stay_below_the_stated_bounds_for_a_decade() {
    let p = params();
    // the bounds worked by hand from the defaults: income_max = 64,000 +
    // 8 x (10 + 8 + 10) x 400 = 153,600; cash 9 x 153,600 + 1,000 =
    // 1,383,400; the most a circle can make is 80 x 1,300 x 1,400 /
    // 1,000,000 = 145 (the best skill, raised by the founders' 40%), so
    // stock 9 x (145 + 8 x 28) = 3,321
    assert_eq!(p.income_max(), 153_600);
    assert_eq!(p.cash_bound(), 1_383_400);
    assert_eq!(p.stock_bound(), 3_321);
    for seed in SEEDS {
        run(seed, WEEKS, |w| {
            let wk = w.week;
            assert!(
                w.cash.iter().all(|&c| (0..=p.cash_bound()).contains(&c)),
                "seed {seed} week {wk}: cash"
            );
            assert!(
                w.savings.iter().all(|&s| (0..=p.savings_bound()).contains(&s)),
                "seed {seed} week {wk}: savings"
            );
            for c in 0..512 {
                let s = w.stock_of(c);
                assert!(
                    (0..=p.stock_bound()).contains(&s),
                    "seed {seed} week {wk}: stock {s} of circle {c}"
                );
            }
        });
    }
}

#[test]
fn the_economy_neither_runs_away_nor_runs_down() {
    for seed in SEEDS {
        let mut held = Vec::new();
        run(seed, WEEKS, |w| held.push(w.money_held()));
        let mid = held[259];
        let end = held[519];
        // the second five years hold between two thirds and three halves of
        // the money at the middle: no runaway, no collapse
        assert!(
            end * 3 >= mid * 2 && end * 2 <= mid * 3,
            "seed {seed}: {mid} at year 5, {end} at year 10"
        );
        assert!(end > 0);
    }
}

#[test]
fn the_economy_never_freezes() {
    for seed in SEEDS {
        let w = run(seed, WEEKS, |_| {});
        for (q, quarter) in w.totals.chunks(13).enumerate() {
            let changed: u32 = quarter.iter().map(|t| t.prices_changed).sum();
            // at least a twentieth of the circle-weeks in each quarter change price
            assert!(
                changed * 20 >= 512 * 13,
                "seed {seed} quarter {q}: {changed} price changes"
            );
            assert!(
                quarter.iter().all(|t| t.outside_units > 0),
                "seed {seed} quarter {q}: a week with no sales"
            );
            assert!(
                quarter.iter().all(|t| t.required_money > 0),
                "seed {seed} quarter {q}: a week with no required trade"
            );
        }
    }
}

#[test]
fn the_same_seed_gives_the_same_decade_and_another_seed_does_not() {
    let a = state_hash(&run(7, WEEKS, |_| {}));
    let b = state_hash(&run(7, WEEKS, |_| {}));
    let c = state_hash(&run(8, WEEKS, |_| {}));
    assert_eq!(a, b);
    assert_ne!(a, c);
}
