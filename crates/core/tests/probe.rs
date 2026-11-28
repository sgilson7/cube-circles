//! A probe, not a test: prints a run's numbers for tuning. `cargo test --test probe -- --ignored --nocapture`.
use tool_core::econ::{Params, World};
use tool_core::layout::Layout;

#[test]
#[ignore]
fn probe() {
    for seed in [1u64, 2] {
        let mut w = World::new(
            {
                let mut p = Params::defaults(Layout { people: 8, cubes: 8 });
                p.spoil = std::env::var("SPOIL")
                    .ok()
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(100);
                p
            },
            seed,
            true,
        );
        let mut c = World::new(
            {
                let mut p = Params::defaults(Layout { people: 8, cubes: 8 });
                p.founders_strength = 0;
                p
            },
            seed,
            false,
        );
        for wk in 0..520 {
            w.step();
            c.step();
            if wk % 52 == 51 || wk < 4 {
                let t = w.totals.last().unwrap();
                let mut prices = w.price.clone();
                prices.sort();
                let mut wl: Vec<i64> = (0..512).map(|i| w.wealth_of(i)).collect();
                wl.sort();
                let cash_max = w.cash.iter().max().unwrap();
                let stock_max = (0..512).map(|i| w.stock_of(i)).max().unwrap();
                println!("s{seed} wk{:>3} in {:>7} prod {:>7} cons {:>7} req {:>7} opt {:>6}/{:>4} dis {} sh {} vio {} pchg {} price {}..{}..{} wealth {}..{}..{} cashmax {} stockmax {} fshare {} ctrl {} sold {} spoil {}",
                    wk+1, t.outside_in, t.production, t.consumption, t.required_money, t.optional_money, t.optional_count, t.discharged, t.short, t.violated, t.prices_changed,
                    prices[0], prices[256], prices[511], wl[0], wl[256], wl[511], cash_max, stock_max, w.share_of(0, w.week as usize), c.share_of(0, c.week as usize), t.outside_units, t.spoiled);
            }
        }
    }
}
