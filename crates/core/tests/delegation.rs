//! The page's second rule set (T9): rigid commitments with delegation in a
//! lean world. Under the published rules every inter-circle flow runs along
//! one of the week's links, which is why the observer's readings there are
//! unchanged by counting money off the links (R2.35); under the second rule
//! set money leaves the links and the ledger still balances. Each test is
//! broken once in tests/breaks.json and seen failing.

use std::collections::BTreeSet;

use tool_core::econ::{Params, World, LEAN_BUDGET};
use tool_core::layout::Layout;

const WEEKS: u32 = 520;

fn linked(w: &World) -> BTreeSet<(u32, u32)> {
    w.links.iter().flat_map(|l| [(l.a, l.b), (l.b, l.a)]).collect()
}

fn off_link_flows(w: &World) -> usize {
    let on = linked(w);
    w.flows
        .iter()
        .filter(|f| !on.contains(&(f.buyer, f.seller)))
        .count()
}

#[test]
fn under_the_published_rules_every_flow_runs_along_a_link() {
    let mut w = World::new(Params::defaults(Layout { people: 8, cubes: 8 }), 1, false);
    for _ in 0..WEEKS {
        w.step();
        assert_eq!(off_link_flows(&w), 0, "week {}", w.week);
    }
}

#[test]
fn the_second_rule_set_moves_money_off_the_links_and_keeps_the_ledger() {
    let mut p = Params::defaults(Layout { people: 8, cubes: 8 });
    p.set_delegation(true);
    let mut w = World::new(p, 1, false);
    let mut off = 0;
    let mut delegated = 0;
    for _ in 0..WEEKS {
        w.step();
        assert!(w.ledger_holds(), "week {}", w.week);
        off += off_link_flows(&w);
        delegated += w.totals.last().map(|t| t.delegated).unwrap_or(0);
    }
    assert!(delegated > 0, "no purchase was delegated in a decade");
    assert!(off > 0, "no money left the links in a decade");
}

#[test]
fn the_rule_switch_sets_three_settings_and_puts_them_back() {
    let mut p = Params::defaults(Layout { people: 6, cubes: 10 });
    p.founders = 5;
    assert!(!p.delegation());
    p.set_delegation(true);
    assert!(p.delegation());
    assert!(p.carry_over && p.delegate);
    assert_eq!(p.budget, LEAN_BUDGET);
    assert_eq!(LEAN_BUDGET, 32_000);
    // everything else is kept
    assert_eq!((p.layout.people, p.layout.cubes, p.founders), (6, 10, 5));
    assert!(!p.release);
    p.set_delegation(false);
    assert!(!p.carry_over && !p.delegate);
    assert_eq!(p.budget, 64_000);
    assert_eq!((p.layout.people, p.layout.cubes, p.founders), (6, 10, 5));
}
