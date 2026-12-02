//! The door into the core. The shim holds one `Session` and forwards
//! `act(name, value)`; every call returns a JSON string: `{"ok": Ui}` or
//! `{"error": "..."}` with a message the page can show as it is.
//!
//! The session holds three runs on one seed (DESIGN.md, Shape): the main
//! run, the control (the same seed with founders of average skill), and the
//! run without required purchases (for the observer's comparison). They
//! draw the same numbers wherever their rules agree.
//!
//! Settings, screens and the play loop all come through `act`, with a
//! dotted name such as `look` or `rank.metric`, so a new option needs a new
//! `match` arm here and no new shim function. (After Peter's Mandible.)

use serde::Serialize;

use crate::econ::{Kind, Params, World};
use crate::layout::Layout;
use crate::observer::{self, Reading};
use crate::page::{self, Strings, UiConf};
use crate::{glossary, view};

/// The tabs of the page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Look,
    Rank,
    Tx,
    Founders,
    Observer,
    Trace,
    Results,
    About,
}

impl Tab {
    pub const ALL: [Tab; 8] = [
        Tab::Look,
        Tab::Rank,
        Tab::Tx,
        Tab::Founders,
        Tab::Observer,
        Tab::Trace,
        Tab::Results,
        Tab::About,
    ];
    pub fn key(self) -> &'static str {
        match self {
            Tab::Look => "look",
            Tab::Rank => "rank",
            Tab::Tx => "tx",
            Tab::Founders => "founders",
            Tab::Observer => "observer",
            Tab::Trace => "trace",
            Tab::Results => "results",
            Tab::About => "about",
        }
    }
}

/// Where the Look tab is: the cube of rings, or one ring, cube (numbered
/// among all cubes), circle or person.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    World,
    Ring(u32),
    Cube(u32),
    Circle(u32),
    Person(u32),
}

/// Which places the Rankings tab ranks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankLevel {
    Rings,
    Cubes,
    Circles,
    People,
}

/// What the Rankings tab ranks them by.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Metric {
    Wealth,
    Revenue,
    Profit,
    Growth,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewState {
    pub tab: Tab,
    pub level: Level,
    pub rank_level: RankLevel,
    pub metric: Metric,
    pub rank_page: usize,
    pub tx_kind: Option<Kind>,
    pub tx_focus: bool,
    pub tx_all_weeks: bool,
    pub tx_page: usize,
    /// Holdings (wealth, cash, savings) as shares of all money in the run
    /// rather than coins (T3).
    pub shares: bool,
}

impl Scores {
    pub fn of(r: &Reading) -> Scores {
        Scores {
            score: r.score,
            optional: r.optional_score,
            attribution: r.attribution,
            chance: r.chance,
            bits: r.bits,
            max_bits: r.max_bits,
            anonymity: r.anonymity,
        }
    }
}

/// The observer's two scores for one week.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Scores {
    pub score: i64,
    pub optional: i64,
    /// Traceability of resale (T4; `observer::traceability`).
    pub attribution: i64,
    pub chance: i64,
    pub bits: i64,
    pub max_bits: i64,
    pub anonymity: i64,
}

/// A term and its definition, for the page's hover hints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hint {
    pub term: String,
    pub definition: String,
}

pub struct Session {
    pub strings: Strings,
    pub conf: UiConf,
    pub glossary: Vec<glossary::Entry>,
    pub seed: u64,
    pub seed_text: String,
    pub params: Params,
    pub main: World,
    pub control: World,
    pub unrequired: World,
    pub opened: Vec<u32>,
    pub obs_main: Vec<Scores>,
    pub obs_unrequired: Vec<Scores>,
    pub reading: Reading,
    pub view: ViewState,
    pub playing: bool,
    pub speed: usize,
    pub message: String,
    pub broken: Option<String>,
}

/// Ledgers the visitor can open at once.
pub const MAX_OPENED: usize = 3;
pub const DEFAULT_SEED: &str = "cube";

/// A seed from text: digits are the number itself; anything else is hashed
/// (FNV-1a), so a word works as a seed too.
pub fn seed_from(text: &str) -> u64 {
    let t = text.trim();
    if !t.is_empty() && t.len() <= 18 && t.bytes().all(|b| b.is_ascii_digit()) {
        return t.parse().unwrap_or(0);
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in t.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Keeps letters, digits and dashes, up to 24 of them, so a seed is safe in
/// an address and on the page.
pub fn clean_seed(text: &str) -> String {
    let s: String = text
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(24)
        .collect();
    if s.is_empty() {
        DEFAULT_SEED.to_string()
    } else {
        s
    }
}

fn number(value: &str) -> Result<i64, String> {
    value
        .trim()
        .parse::<i64>()
        .map_err(|_| format!("\"{value}\" is not a whole number."))
}

fn place(value: &str, limit: u32) -> Result<u32, String> {
    let n = number(value)?;
    if n < 0 || n >= limit as i64 {
        return Err(format!("There is no place {n}."));
    }
    Ok(n as u32)
}

impl Session {
    /// Opens a session from the page's three data files. A file that cannot
    /// be used leaves the session broken: every call then returns the
    /// error, so the shim needs no branch.
    pub fn open(strings_json: &str, conf_json: &str, glossary_md: &str) -> Session {
        let parsed = (|| -> Result<(Strings, UiConf, Vec<glossary::Entry>), String> {
            let strings = page::parse_strings(strings_json).map_err(|e| e.message())?;
            let conf = page::parse_conf(conf_json)?;
            let entries = glossary::parse(glossary_md).map_err(|e| e.message())?;
            Ok((strings, conf, entries))
        })();
        let (strings, conf, entries, broken) = match parsed {
            Ok((s, c, g)) => (s, c, g, None),
            Err(e) => (
                Strings::new(),
                UiConf {
                    map_w: 1,
                    map_h: 1,
                    world_scale: 1,
                    world_ring_r: 1,
                    world_dot_r: 1,
                    ring_r: 1,
                    ring_cube_scale: 1,
                    ring_dot_r: 1,
                    cube_scale: 1,
                    cube_node_r: 1,
                    circle_r: 1,
                    circle_node_r: 1,
                    circle_hub_r: 1,
                    label_gap: 1,
                    stub: 1,
                    chart_w: 1,
                    chart_h: 1,
                    chart_pad: 1,
                    chart_points: 2,
                    rows: 1,
                    speeds: vec![[1, 1000, 1]],
                    start_speed: 0,
                    max_weeks: 1,
                },
                Vec::new(),
                Some(e),
            ),
        };
        let params = Params::defaults(Layout { people: 8, cubes: 8 });
        let seed_text = DEFAULT_SEED.to_string();
        let seed = seed_from(&seed_text);
        let speed = (conf.start_speed.max(0) as usize).min(conf.speeds.len() - 1);
        let mut s = Session {
            main: World::new(params.clone(), seed, true),
            control: World::new(params.clone(), seed, false),
            unrequired: World::new(params.clone(), seed, false),
            strings,
            conf,
            glossary: entries,
            seed,
            seed_text,
            params,
            opened: Vec::new(),
            obs_main: Vec::new(),
            obs_unrequired: Vec::new(),
            reading: Reading::default(),
            view: ViewState {
                tab: Tab::Look,
                level: Level::World,
                rank_level: RankLevel::Circles,
                metric: Metric::Wealth,
                rank_page: 0,
                tx_kind: None,
                tx_focus: false,
                tx_all_weeks: false,
                tx_page: 0,
                shares: true,
            },
            playing: true,
            speed,
            message: String::new(),
            broken,
        };
        s.rebuild(0);
        s
    }

    /// The three runs from week 0 on the current seed and settings, run to
    /// `target` weeks.
    pub fn rebuild(&mut self, target: u32) {
        let mut control = self.params.clone();
        control.founders_strength = 0;
        let mut unrequired = self.params.clone();
        unrequired.required = false;
        self.main = World::new(self.params.clone(), self.seed, true);
        self.control = World::new(control, self.seed, false);
        self.unrequired = World::new(unrequired, self.seed, false);
        self.obs_main.clear();
        self.obs_unrequired.clear();
        self.reading = Reading::default();
        for _ in 0..target.min(self.max_weeks()) {
            self.step();
        }
    }

    pub fn max_weeks(&self) -> u32 {
        self.conf.max_weeks.max(1) as u32
    }

    /// One week in all three runs, then the observer's reading of the main
    /// run and of the run without required purchases.
    pub fn step(&mut self) {
        if self.main.week >= self.max_weeks() {
            self.playing = false;
            return;
        }
        self.main.step();
        self.control.step();
        self.unrequired.step();
        let q = self.params.required_units;
        let reference = self.main.reference.clone();
        let expected = move |_buyer: u32, seller: u32| q * reference[seller as usize / 8];
        let r = observer::read(&self.main.links, &self.main.flows, &self.opened, &expected);
        self.obs_main.push(Scores::of(&r));
        self.reading = r;
        let r2 = observer::read(
            &self.unrequired.links,
            &self.unrequired.flows,
            &self.opened,
            &|_, _| 0,
        );
        self.obs_unrequired.push(Scores::of(&r2));
    }

    fn reread(&mut self) {
        if self.main.week == 0 {
            return;
        }
        let q = self.params.required_units;
        let reference = self.main.reference.clone();
        let expected = move |_buyer: u32, seller: u32| q * reference[seller as usize / 8];
        self.reading = observer::read(&self.main.links, &self.main.flows, &self.opened, &expected);
        if let Some(last) = self.obs_main.last_mut() {
            *last = Scores::of(&self.reading);
        }
        let r2 = observer::read(
            &self.unrequired.links,
            &self.unrequired.flows,
            &self.opened,
            &|_, _| 0,
        );
        if let Some(last) = self.obs_unrequired.last_mut() {
            *last = Scores::of(&r2);
        }
    }

    pub fn layout(&self) -> Layout {
        self.params.layout
    }

    /// The address's query string for this world: the seed, and any setting
    /// that is not the default.
    pub fn query(&self) -> String {
        let d = Params::defaults(Layout { people: 8, cubes: 8 });
        let mut q = format!("?seed={}", self.seed_text);
        if self.params.founders != d.founders {
            q.push_str(&format!("&founders={}", self.params.founders));
        }
        if self.params.founders_strength != d.founders_strength {
            q.push_str(&format!("&strength={}", self.params.founders_strength));
        }
        if self.params.layout.people != 8 {
            q.push_str(&format!("&people={}", self.params.layout.people));
        }
        if self.params.layout.cubes != 8 {
            q.push_str(&format!("&cubes={}", self.params.layout.cubes));
        }
        if self.params.delegation() {
            q.push_str("&rules=delegation");
        }
        q
    }

    fn read_query(&mut self, search: &str) -> Result<(), String> {
        let mut week = 0u32;
        // An address without `rules` is the published rules.
        self.params.set_delegation(false);
        for part in search.trim_start_matches('?').split('&') {
            let (k, v) = part.split_once('=').unwrap_or((part, ""));
            match k {
                "seed" => {
                    self.seed_text = clean_seed(v);
                    self.seed = seed_from(&self.seed_text);
                }
                "founders" => self.params.founders = number(v).unwrap_or(0).max(0) as u32,
                "strength" => self.params.founders_strength = number(v).unwrap_or(400).clamp(0, 2000),
                "people" => self.params.layout.people = number(v).unwrap_or(8).clamp(3, 12) as u32,
                "cubes" => self.params.layout.cubes = number(v).unwrap_or(8).clamp(3, 12) as u32,
                "week" => week = number(v).unwrap_or(0).max(0) as u32,
                "rules" => self.params.set_delegation(v == "delegation"),
                _ => {}
            }
        }
        if self.params.founders >= self.layout().circles() {
            self.params.founders = 0;
        }
        self.rebuild(week);
        Ok(())
    }

    fn focus_valid(&mut self) {
        let l = self.layout();
        let ok = match self.view.level {
            Level::World => true,
            Level::Ring(r) => r < crate::layout::RINGS,
            Level::Cube(k) => k < l.all_cubes(),
            Level::Circle(c) => c < l.circles(),
            Level::Person(p) => p < l.persons(),
        };
        if !ok {
            self.view.level = Level::World;
        }
    }

    fn look(&mut self, value: &str) -> Result<(), String> {
        let l = self.layout();
        let (kind, n) = value.split_once(':').unwrap_or((value, ""));
        self.view.level = match kind {
            "world" => Level::World,
            "ring" => Level::Ring(place(n, crate::layout::RINGS)?),
            "cube" => Level::Cube(place(n, l.all_cubes())?),
            "circle" => Level::Circle(place(n, l.circles())?),
            "person" => Level::Person(place(n, l.persons())?),
            other => return Err(format!("There is no place \"{other}\".")),
        };
        self.view.tab = Tab::Look;
        self.view.tx_page = 0;
        Ok(())
    }

    fn apply(&mut self, name: &str, value: &str) -> Result<(), String> {
        self.message.clear();
        match name {
            "url.read" => self.read_query(value)?,
            "tick" => {
                if self.playing {
                    let n = self.conf.speeds[self.speed][2].max(1);
                    for _ in 0..n {
                        self.step();
                    }
                }
            }
            "play" => {
                if self.main.week >= self.max_weeks() {
                    return Err(self.text("msg.end"));
                }
                self.playing = true;
            }
            "pause" => self.playing = false,
            "step" => {
                self.playing = false;
                self.step();
            }
            "speed" => {
                let n = number(value)?;
                if n < 0 || n as usize >= self.conf.speeds.len() {
                    return Err(format!("There is no speed {n}."));
                }
                self.speed = n as usize;
            }
            "jump" => {
                let target = number(value)?.clamp(0, self.max_weeks() as i64) as u32;
                self.playing = false;
                if target < self.main.week {
                    self.rebuild(target);
                } else {
                    while self.main.week < target {
                        self.step();
                    }
                }
            }
            "seed" | "seed.random" => {
                self.seed_text = clean_seed(value);
                self.seed = seed_from(&self.seed_text);
                self.opened.clear();
                self.rebuild(0);
                self.playing = true;
            }
            "tab" => {
                self.view.tab = Tab::ALL
                    .iter()
                    .copied()
                    .find(|t| t.key() == value)
                    .ok_or_else(|| format!("There is no tab \"{value}\"."))?;
            }
            "look" => self.look(value)?,
            "units" => {
                self.view.shares = match value {
                    "shares" => true,
                    "coins" => false,
                    other => return Err(format!("There are no units \"{other}\".")),
                };
            }
            "rank.level" => {
                self.view.rank_level = match value {
                    "rings" => RankLevel::Rings,
                    "cubes" => RankLevel::Cubes,
                    "circles" => RankLevel::Circles,
                    "people" => RankLevel::People,
                    other => return Err(format!("There is no level \"{other}\".")),
                };
                self.view.rank_page = 0;
            }
            "rank.metric" => {
                self.view.metric = match value {
                    "wealth" => Metric::Wealth,
                    "revenue" => Metric::Revenue,
                    "profit" => Metric::Profit,
                    "growth" => Metric::Growth,
                    other => return Err(format!("There is no measure \"{other}\".")),
                };
                self.view.rank_page = 0;
            }
            "rank.page" => self.view.rank_page = number(value)?.max(0) as usize,
            "tx.kind" => {
                self.view.tx_kind = if value == "all" {
                    None
                } else {
                    Some(
                        Kind::ALL
                            .iter()
                            .copied()
                            .find(|k| k.key() == value)
                            .ok_or_else(|| format!("There is no kind \"{value}\"."))?,
                    )
                };
                self.view.tx_page = 0;
            }
            "tx.focus" => {
                self.view.tx_focus = value == "on";
                self.view.tx_page = 0;
            }
            "tx.weeks" => {
                self.view.tx_all_weeks = value == "all";
                self.view.tx_page = 0;
            }
            "tx.page" => self.view.tx_page = number(value)?.max(0) as usize,
            "tx.show" => {
                self.look(value)?;
                self.view.tab = Tab::Tx;
                self.view.tx_focus = true;
            }
            "founders.place" => {
                self.params.founders = place(value, self.layout().circles())?;
                let week = self.main.week;
                self.rebuild(week);
            }
            "founders.strength" => {
                self.params.founders_strength = number(value)?.clamp(0, 2000);
                let week = self.main.week;
                self.rebuild(week);
            }
            "ledger.open" => {
                let c = place(value, self.layout().circles())?;
                if !self.opened.contains(&c) {
                    if self.opened.len() >= MAX_OPENED {
                        return Err(self.text("msg.ledgers.full"));
                    }
                    self.opened.push(c);
                }
                self.reread();
            }
            "ledger.close" => {
                let c = place(value, self.layout().circles())?;
                self.opened.retain(|&o| o != c);
                self.reread();
            }
            "size.people" | "size.cubes" => {
                let n = number(value)?;
                if !(3..=12).contains(&n) {
                    return Err(self.text("msg.size"));
                }
                if name == "size.people" {
                    self.params.layout.people = n as u32;
                } else {
                    self.params.layout.cubes = n as u32;
                }
                if self.params.founders >= self.layout().circles() {
                    self.params.founders = 0;
                }
                self.opened.clear();
                self.view.level = Level::World;
                let week = self.main.week;
                self.rebuild(week);
            }
            "rules" => {
                let on = match value {
                    "published" => false,
                    "delegation" => true,
                    _ => return Err(self.text("msg.rules")),
                };
                if on != self.params.delegation() {
                    self.params.set_delegation(on);
                    self.opened.clear();
                    let week = self.main.week;
                    self.rebuild(week);
                }
            }
            other => return Err(format!("Unknown action \"{other}\".")),
        }
        self.focus_valid();
        if self.main.week >= self.max_weeks() && self.playing {
            self.playing = false;
            self.message = self.text("msg.end");
        }
        Ok(())
    }

    /// A string by key; a missing key shows as `[key]` so a test finds it.
    pub fn text(&self, key: &str) -> String {
        self.strings
            .get(key)
            .cloned()
            .unwrap_or_else(|| format!("[{key}]"))
    }

    /// The glossary's hints with each `{placeholder}` filled from the rules.
    pub fn hints(&self) -> Vec<Hint> {
        let p = &self.params;
        let values = [
            ("people", p.layout.people.to_string()),
            ("cubes", p.layout.cubes.to_string()),
            ("circles", p.layout.circles().to_string()),
            ("persons", p.layout.persons().to_string()),
            ("required_units", p.required_units.to_string()),
            ("required_spread", p.required_spread.to_string()),
            ("optional_units", p.optional_units.to_string()),
            ("budget", view::money(p.budget)),
            ("output", p.output.to_string()),
            ("pay", view::pct(p.pay)),
            ("spoil", view::pct(p.spoil)),
            ("consume", view::pct(p.consume)),
            ("strength", view::pct(p.founders_strength)),
            ("max_opened", MAX_OPENED.to_string()),
            ("delegate_margin", p.delegate_margin.to_string()),
            ("lean_budget", view::money(crate::econ::LEAN_BUDGET)),
            ("visibility_step", view::pct(p.visibility_step)),
            ("visibility_sources", p.visibility_sources.to_string()),
            ("sell_target", view::pct(p.sell_target)),
            ("price_step", view::pct(p.price_up)),
        ];
        self.glossary
            .iter()
            .map(|e| Hint {
                term: e.term.clone(),
                definition: page::fill(&e.definition, &values),
            })
            .collect()
    }

    /// Applies one named action and returns what the page draws.
    pub fn act(&mut self, name: &str, value: &str) -> String {
        if let Some(e) = &self.broken {
            return serde_json::json!({ "error": e }).to_string();
        }
        match self.apply(name, value) {
            Ok(()) => serde_json::json!({ "ok": view::ui(self) }).to_string(),
            Err(e) => {
                self.message = e;
                serde_json::json!({ "ok": view::ui(self) }).to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STRINGS: &str = r#"{"title": "T", "intro": "I", "msg.end": "The end."}"#;
    const CONF: &str = r#"{"map_w":1000,"map_h":600,"world_scale":200,"world_ring_r":60,"world_dot_r":10,"ring_r":200,"ring_cube_scale":40,"ring_dot_r":6,"cube_scale":200,"cube_node_r":30,"circle_r":200,"circle_node_r":30,"circle_hub_r":60,"label_gap":16,"stub":80,"chart_w":600,"chart_h":160,"chart_pad":30,"chart_points":104,"rows":25,"speeds":[[1,1000,1],[4,250,1]],"start_speed":1,"max_weeks":60}"#;
    const GLOSSARY: &str = "### Circle\n\nA group of {people} people.\n";

    fn json(text: &str) -> serde_json::Value {
        serde_json::from_str(text).unwrap()
    }

    #[test]
    fn a_session_opens_on_week_zero_and_fills_the_glossary() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        let v = json(&s.act("pause", ""));
        assert_eq!(v["ok"]["title"], "T");
        assert_eq!(v["ok"]["week"], 0);
        assert_eq!(v["ok"]["hints"][0]["definition"], "A group of 8 people.");
    }

    #[test]
    fn a_bad_file_makes_every_call_an_error() {
        let mut s = Session::open(r#"{"title": "", "intro": "I"}"#, CONF, "");
        let v = json(&s.act("tick", ""));
        assert_eq!(v["error"], "The strings file has an empty \"title\".");
    }

    #[test]
    fn an_unknown_action_is_refused_by_name() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        let v = json(&s.act("screen.jump", "start"));
        assert_eq!(v["ok"]["message"], "Unknown action \"screen.jump\".");
    }

    #[test]
    fn ticks_step_while_playing_and_not_while_paused() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        s.act("tick", "");
        assert_eq!(s.main.week, 1);
        s.act("pause", "");
        s.act("tick", "");
        assert_eq!(s.main.week, 1);
        s.act("step", "");
        assert_eq!(s.main.week, 2);
    }

    #[test]
    fn the_run_stops_at_the_last_week() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        s.act("jump", "60");
        assert_eq!(s.main.week, 60);
        s.act("play", "");
        assert!(!s.playing);
        assert_eq!(s.message, "The end.");
        // even if the loop ticks again, no week runs past the last
        s.playing = true;
        s.step();
        assert_eq!(s.main.week, 60);
    }

    #[test]
    fn jumping_back_replays_the_same_history() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        s.act("jump", "20");
        let at20 = s.main.cash.clone();
        s.act("jump", "30");
        s.act("jump", "20");
        assert_eq!(s.main.cash, at20);
    }

    #[test]
    fn a_seed_in_the_address_gives_the_same_world_and_another_differs() {
        let mut a = Session::open(STRINGS, CONF, GLOSSARY);
        a.act("url.read", "?seed=pizza&week=10");
        let mut b = Session::open(STRINGS, CONF, GLOSSARY);
        b.act("url.read", "?seed=pizza&week=10");
        let mut c = Session::open(STRINGS, CONF, GLOSSARY);
        c.act("url.read", "?seed=pasta&week=10");
        assert_eq!(a.main.week, 10);
        assert_eq!(a.main.cash, b.main.cash);
        assert_ne!(a.main.cash, c.main.cash);
        assert_eq!(a.query(), "?seed=pizza");
    }

    #[test]
    fn seeds_are_cleaned_for_the_address() {
        assert_eq!(clean_seed("  a b<c>&d "), "abcd");
        assert_eq!(clean_seed("<>"), "cube");
        assert_eq!(seed_from("42"), 42);
        assert_ne!(seed_from("x"), seed_from("y"));
    }

    #[test]
    fn at_most_three_ledgers_open() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        for c in ["1", "2", "3"] {
            s.act("ledger.open", c);
        }
        assert_eq!(s.opened, vec![1, 2, 3]);
        s.act("ledger.open", "4");
        assert_eq!(s.opened, vec![1, 2, 3]);
        s.act("ledger.close", "2");
        assert_eq!(s.opened, vec![1, 3]);
    }

    #[test]
    fn the_rule_set_is_chosen_on_the_page_and_kept_in_the_address() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        s.act("jump", "3");
        let v = json(&s.act("rules", "delegation"));
        assert!(v["ok"].is_object(), "{v}");
        assert_eq!(s.main.week, 3);
        assert!(s.params.delegation());
        assert_eq!(s.params.budget, 32_000);
        assert!(s.main.params.delegate && s.control.params.delegate && s.unrequired.params.delegate);
        assert_eq!(s.query(), "?seed=cube&rules=delegation");
        // an address without the key is the published rules
        s.act("url.read", "?seed=cube&week=2");
        assert!(!s.params.delegation());
        assert_eq!(s.params.budget, 64_000);
        s.act("url.read", "?seed=cube&rules=delegation");
        assert!(s.params.delegation());
        s.act("rules", "published");
        assert!(!s.params.delegation());
        assert_eq!(s.query(), "?seed=cube");
        let bad = json(&s.act("rules", "loose"));
        assert_eq!(bad["ok"]["message"], s.text("msg.rules"));
    }

    #[test]
    fn moving_the_founders_reruns_to_the_same_week() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        s.act("jump", "12");
        s.act("founders.place", "100");
        assert_eq!(s.main.week, 12);
        assert_eq!(s.params.founders, 100);
        assert_eq!(s.query(), "?seed=cube&founders=100");
        // the control never has founders, so moving them leaves it as it was
        let mut t = Session::open(STRINGS, CONF, GLOSSARY);
        t.act("jump", "12");
        assert_eq!(s.control.cash, t.control.cash);
    }

    #[test]
    fn the_three_runs_differ_only_where_their_rules_do() {
        let mut s = Session::open(STRINGS, CONF, GLOSSARY);
        s.act("founders.strength", "0");
        s.act("jump", "15");
        // with founders' strength 0 the main run is the control
        assert_eq!(s.main.cash, s.control.cash);
        assert!(s.unrequired.commitments.is_empty());
        assert_ne!(s.main.cash, s.unrequired.cash);
    }
}
