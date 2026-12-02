//! Every screen of the page, drawn from the real data files: no string key
//! is missing, no placeholder is left unfilled, and the views hold across a
//! run (CLAUDE.md rule 11: strings come from data/strings.json).

use std::fs;
use std::path::{Path, PathBuf};

use tool_core::api::Session;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

fn session() -> Session {
    let read = |p: &str| fs::read_to_string(root().join(p)).unwrap();
    Session::open(
        &read("data/strings.json"),
        &read("data/ui.json"),
        &read("GLOSSARY.md"),
    )
}

/// Missing keys show as [key]; unfilled placeholders as {name}.
fn problems(out: &str) -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(out).unwrap();
    assert!(v.get("ok").is_some(), "error: {out}");
    let mut found = Vec::new();
    let mut stack = vec![&v["ok"]];
    while let Some(x) = stack.pop() {
        match x {
            serde_json::Value::String(s) => {
                if (s.starts_with('[') && s.ends_with(']')) || (s.contains('{') && s.contains('}')) {
                    found.push(s.clone());
                }
            }
            serde_json::Value::Array(a) => stack.extend(a.iter()),
            serde_json::Value::Object(o) => stack.extend(o.values()),
            _ => {}
        }
    }
    found
}

#[test]
fn every_screen_draws_with_every_string_filled() {
    for rules in ["published", "delegation"] {
        every_screen(rules);
    }
}

fn every_screen(rules: &str) {
    let mut s = session();
    let mut all = Vec::new();
    all.extend(problems(&s.act("rules", rules)));
    for week in ["0", "60"] {
        all.extend(problems(&s.act("jump", week)));
        for tab in [
            "look", "rank", "tx", "founders", "observer", "trace", "results", "about",
        ] {
            all.extend(problems(&s.act("tab", tab)));
        }
        for place in [
            "world",
            "ring:2",
            "cube:21",
            "circle:171",
            "person:1372",
            "circle:0",
        ] {
            all.extend(problems(&s.act("look", place)));
        }
        for level in ["rings", "cubes", "circles", "people"] {
            s.act("tab", "rank");
            all.extend(problems(&s.act("rank.level", level)));
            for metric in ["wealth", "revenue", "profit", "growth"] {
                all.extend(problems(&s.act("rank.metric", metric)));
            }
        }
        s.act("look", "circle:171");
        all.extend(problems(&s.act("tx.show", "circle:171")));
        for kind in [
            "all",
            "required",
            "optional",
            "outside",
            "production",
            "pay",
            "consumption",
        ] {
            all.extend(problems(&s.act("tx.kind", kind)));
        }
        all.extend(problems(&s.act("tx.weeks", "all")));
        all.extend(problems(&s.act("tx.page", "3")));
        all.extend(problems(&s.act("ledger.open", "171")));
        all.extend(problems(&s.act("tab", "observer")));
    }
    all.extend(problems(&s.act("jump", "1040")));
    all.extend(problems(&s.act("play", "")));
    all.sort();
    all.dedup();
    assert!(all.is_empty(), "unfilled strings under {rules}: {all:?}");
}

/// Thousands with commas, as the page writes counts.
fn commas(n: u32) -> String {
    let d = n.to_string();
    let mut out = String::new();
    for (i, ch) in d.chars().enumerate() {
        if i > 0 && (d.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// Under rigid commitments the cube map draws a delegated payment between
/// two corners that share no edge as a dotted line with its own tip, the
/// rules panel says what delegation does, and the observer's note says how
/// it scores money off the links (T9).
#[test]
fn the_second_rule_set_shows_on_the_map_and_in_the_words() {
    let mut s = session();
    s.act("pause", "");
    s.act("rules", "delegation");
    let mut found = None;
    while found.is_none() && s.main.week < 1040 {
        s.step();
        found = s
            .main
            .flows
            .iter()
            .find(|f| f.buyer / 8 == f.seller / 8 && ((f.buyer % 8) ^ (f.seller % 8)).count_ones() > 1)
            .map(|f| (f.buyer, f.seller));
    }
    let (a, b) = found.expect("no delegated payment across a cube in the run");
    let out = s.act("look", &format!("cube:{}", a / 8));
    assert!(out.contains("link offlink"), "no dotted line for {a} to {b}");
    let tip = s.text("tip.offlink");
    let lead = tip.split('{').next().unwrap_or("");
    let after = &tip[tip.find("{ab}").unwrap() + 4..];
    assert!(out.contains(after), "no off-link tip: {after}");
    assert!(lead.is_empty() || out.contains(lead));
    let week = s.act("look", "world");
    let t = s.main.totals.last().unwrap();
    let counts = s
        .text("kv.required.value.delegation")
        .replace("{done}", &commas(t.discharged))
        .replace("{delegated}", &commas(t.delegated))
        .replace("{short}", &commas(t.short))
        .replace("{violated}", &commas(t.violated));
    assert!(week.contains(&counts), "no delegated count: {counts}");
    let about = s.act("tab", "about");
    assert!(about.contains(&s.text("rule.4.delegation")));
    let obs = s.act("tab", "observer");
    assert!(obs.contains(&s.text("note.observer.offlink")));
    // the published rules draw neither
    s.act("rules", "published");
    let about = s.act("tab", "about");
    assert!(!about.contains(&s.text("rule.4.delegation")));
    assert!(about.contains(&s.text("rule.4")));
    let obs = s.act("tab", "observer");
    assert!(!obs.contains(&s.text("note.observer.offlink")));
}

#[test]
fn the_page_learns_the_hand_worked_counts_from_the_glossary() {
    let mut s = session();
    let v: serde_json::Value = serde_json::from_str(&s.act("pause", "")).unwrap();
    let hints = v["ok"]["hints"].as_array().unwrap();
    let def = |term: &str| {
        hints.iter().find(|h| h["term"] == term).unwrap()["definition"]
            .as_str()
            .unwrap()
            .to_string()
    };
    assert!(
        def("Cube of rings").contains("512 circles and 4096 people"),
        "{}",
        def("Cube of rings")
    );
    // the default average, 10, and spread, 8, filled into the definition
    let r = def("Required purchase");
    assert!(r.contains("10 on average, more or fewer by up to 8"), "{r}");
}

/// The value of the row labelled `key` in the panel `id` of a ui reply.
fn kv(out: &str, id: &str, key: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(out).unwrap();
    let panel = v["ok"]["panels"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == id)
        .unwrap_or_else(|| panic!("no panel {id}"));
    let row = panel["kv"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r[0] == key)
        .unwrap_or_else(|| panic!("no row {key}"));
    row[1].as_str().unwrap().to_string()
}

#[test]
fn holdings_show_as_shares_until_coins_are_chosen() {
    let mut s = session();
    s.act("pause", "");
    s.act("jump", "0");
    // before the first week every circle holds its 8,000 starting coins
    // and nobody has savings: 8,000 of 512 x 8,000 is 1/512, 0.195%
    let out = s.act("look", "circle:0");
    assert_eq!(kv(&out, "place", "Wealth"), "0.195%");
    assert_eq!(kv(&out, "place", "Cash"), "0.195%");
    let out = s.act("units", "coins");
    assert_eq!(kv(&out, "place", "Wealth"), "8,000");
    let out = s.act("units", "shares");
    assert_eq!(kv(&out, "place", "Wealth"), "0.195%");
    // an unknown unit is reported and changes nothing
    let out = s.act("units", "pints");
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(v["ok"]["message"], "There are no units \"pints\".");
    assert_eq!(kv(&out, "place", "Wealth"), "0.195%");
}
