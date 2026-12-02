//! What the page draws, built from a session: the controls, the tabs, the
//! map's draw list in whole-number coordinates, and the panels and tables.
//! The page builds the DOM and the SVG from this and decides nothing.
//!
//! Tiers (fifths by wealth among places of one level) are carried by a
//! class and by a text label, never by colour alone (BRIEF.md,
//! Accessibility). Lines that mean different runs differ in pattern too.

use std::collections::BTreeMap;

use serde::Serialize;

use crate::api::{Hint, Level, Metric, RankLevel, Session, Tab, MAX_OPENED};
use crate::econ::{Kind, Status, Tx, World, OUTSIDE, SINK};
use crate::layout::{cube_edges, CORNERS, RINGS};
use crate::page::fill;
use crate::stats;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Act {
    pub name: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Action {
    pub name: String,
    pub value: String,
    pub label: String,
    #[serde(skip_serializing_if = "is_false")]
    pub current: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub random: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Field {
    pub name: String,
    pub label: String,
    pub value: String,
    pub button: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct Shape {
    pub k: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cls: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub x2: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub y2: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub r: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub w: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub h: Option<i64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pts: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub tip: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub act: Option<Act>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Figure {
    pub view: String,
    pub label: String,
    pub shapes: Vec<Shape>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub cells: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub act: Option<Act>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub cls: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Table {
    pub cols: Vec<String>,
    pub rows: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub pager: Vec<Action>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct Panel {
    pub id: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub heading: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub text: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub kv: Vec<[String; 2]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<Table>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figure: Option<Figure>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub actions: Vec<Action>,
    /// Spans the whole width (wide tables and charts).
    #[serde(skip_serializing_if = "is_false")]
    pub wide: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ui {
    pub title: String,
    pub week: u32,
    pub week_label: String,
    pub status: String,
    pub playing: bool,
    pub tick_ms: i64,
    pub query: String,
    pub message: String,
    pub controls: Vec<Action>,
    pub fields: Vec<Field>,
    pub tab: String,
    pub tabs: Vec<Action>,
    pub crumbs: Vec<Action>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub figure: Option<Figure>,
    pub panels: Vec<Panel>,
    pub hints: Vec<Hint>,
}

/// A chart's vertical range: the data's own lowest and highest values,
/// widened by a tenth of the span each way (and never a span of 0).
fn chart_range(series: &[(Vec<i64>, &str, String)]) -> (i64, i64) {
    let lo = series.iter().flat_map(|s| s.0.iter()).copied().min().unwrap_or(0);
    let hi = series.iter().flat_map(|s| s.0.iter()).copied().max().unwrap_or(1);
    let pad = ((hi - lo) / 10).max(1);
    ((lo - pad).max(if lo >= 0 { 0 } else { i64::MIN }), hi + pad)
}

fn is_false(b: &bool) -> bool {
    !*b
}

// ---------------------------------------------------------------- numbers

/// Whole coins with thousands separators.
pub fn money(v: i64) -> String {
    let digits = v.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if v < 0 {
        format!("-{out}")
    } else {
        out
    }
}

/// Permille as a percentage with one decimal.
pub fn pct(permille: i64) -> String {
    let sign = if permille < 0 { "-" } else { "" };
    let a = permille.abs();
    format!("{sign}{}.{}%", a / 10, a % 10)
}

/// Thousandths as a decimal with up to two places.
pub fn decimal(thousandths: i64) -> String {
    let sign = if thousandths < 0 { "-" } else { "" };
    let a = (thousandths.abs() + 5) / 10;
    format!("{sign}{}.{:02}", a / 100, a % 100)
}

// --------------------------------------------------------------- geometry

const SIN: [i64; 91] = [
    0, 175, 349, 523, 698, 872, 1045, 1219, 1392, 1564, 1736, 1908, 2079, 2250, 2419, 2588, 2756, 2924, 3090,
    3256, 3420, 3584, 3746, 3907, 4067, 4226, 4384, 4540, 4695, 4848, 5000, 5150, 5299, 5446, 5592, 5736,
    5878, 6018, 6157, 6293, 6428, 6561, 6691, 6820, 6947, 7071, 7193, 7314, 7431, 7547, 7660, 7771, 7880,
    7986, 8090, 8192, 8290, 8387, 8480, 8572, 8660, 8746, 8829, 8910, 8988, 9063, 9135, 9205, 9272, 9336,
    9397, 9455, 9511, 9563, 9613, 9659, 9703, 9744, 9781, 9816, 9848, 9877, 9903, 9925, 9945, 9962, 9976,
    9986, 9994, 9998, 10000,
];

/// Sine of whole degrees, times 10,000.
pub fn sin_deg(deg: i64) -> i64 {
    let a = deg.rem_euclid(360);
    match a {
        0..=90 => SIN[a as usize],
        91..=180 => SIN[(180 - a) as usize],
        181..=270 => -SIN[(a - 180) as usize],
        _ => -SIN[(360 - a) as usize],
    }
}

pub fn cos_deg(deg: i64) -> i64 {
    sin_deg(deg + 90)
}

/// The `k`th of `n` points round a circle, starting at the top and going
/// clockwise.
pub fn polar(cx: i64, cy: i64, r: i64, k: i64, n: i64) -> (i64, i64) {
    let deg = k * 360 / n.max(1) - 90;
    (cx + r * cos_deg(deg) / 10_000, cy + r * sin_deg(deg) / 10_000)
}

/// A corner of a cube drawn in an oblique (cabinet) view, centred on
/// (cx, cy): x runs right, z up, and depth (y) goes up and to the right at
/// 45 and 30 hundredths of the side, so no two corners land on one point.
pub fn iso(cx: i64, cy: i64, s: i64, corner: u32) -> (i64, i64) {
    let x = (corner & 1) as i64;
    let y = ((corner >> 1) & 1) as i64;
    let z = ((corner >> 2) & 1) as i64;
    (
        cx + (2 * x - 1) * s / 2 + (2 * y - 1) * s * 45 / 200,
        cy - (2 * z - 1) * s / 2 - (2 * y - 1) * s * 30 / 200,
    )
}

fn act(name: &str, value: impl ToString) -> Option<Act> {
    Some(Act {
        name: name.into(),
        value: value.to_string(),
    })
}

fn line(x: i64, y: i64, x2: i64, y2: i64, cls: &str) -> Shape {
    Shape {
        k: "line",
        cls: cls.into(),
        x: Some(x),
        y: Some(y),
        x2: Some(x2),
        y2: Some(y2),
        ..Shape::default()
    }
}

fn dot(x: i64, y: i64, r: i64, cls: &str) -> Shape {
    Shape {
        k: "circle",
        cls: cls.into(),
        x: Some(x),
        y: Some(y),
        r: Some(r),
        ..Shape::default()
    }
}

fn square(x: i64, y: i64, r: i64, cls: &str) -> Shape {
    Shape {
        k: "rect",
        cls: cls.into(),
        x: Some(x - r),
        y: Some(y - r),
        w: Some(2 * r),
        h: Some(2 * r),
        ..Shape::default()
    }
}

fn label(x: i64, y: i64, text: String, cls: &str) -> Shape {
    Shape {
        k: "text",
        cls: cls.into(),
        x: Some(x),
        y: Some(y),
        text,
        ..Shape::default()
    }
}

fn with(mut s: Shape, tip: String, a: Option<Act>) -> Shape {
    s.tip = tip;
    s.act = a;
    s
}

// ------------------------------------------------------------- the model

/// Wealth ranks and the fifth each place falls in, for the current week.
pub struct Tiers {
    pub circle: Vec<i64>,
    pub cube: Vec<i64>,
    pub ring: Vec<i64>,
    pub person: Vec<i64>,
}

/// Tier 1 is the richest fifth, tier 5 the poorest.
fn tiers_of(values: &[i64]) -> Vec<i64> {
    let n = values.len();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| values[b].cmp(&values[a]).then(a.cmp(&b)));
    let mut tier = vec![0; n];
    for (rank, &i) in order.iter().enumerate() {
        tier[i] = (rank * 5 / n.max(1)) as i64 + 1;
    }
    tier
}

impl Session {
    fn w(&self) -> &World {
        &self.main
    }

    fn weeks(&self) -> usize {
        self.main.week as usize
    }

    fn circle_wealth_now(&self) -> Vec<i64> {
        let l = self.layout();
        (0..l.circles()).map(|c| self.main.wealth_of(c)).collect()
    }

    pub fn tiers(&self) -> Tiers {
        let l = self.layout();
        let cw = self.circle_wealth_now();
        let cubes: Vec<i64> = (0..l.all_cubes() as usize)
            .map(|k| cw[k * 8..k * 8 + 8].iter().sum())
            .collect();
        let per_ring = (l.cubes * CORNERS) as usize;
        let rings: Vec<i64> = (0..RINGS as usize)
            .map(|r| cw[r * per_ring..(r + 1) * per_ring].iter().sum())
            .collect();
        Tiers {
            circle: tiers_of(&cw),
            cube: tiers_of(&cubes),
            ring: tiers_of(&rings),
            person: tiers_of(&self.main.savings),
        }
    }

    /// The circles a place covers.
    fn circles_in(&self, level: Level) -> Vec<u32> {
        let l = self.layout();
        match level {
            Level::World => (0..l.circles()).collect(),
            Level::Ring(r) => (0..l.cubes * CORNERS)
                .map(|i| r * l.cubes * CORNERS + i)
                .collect(),
            Level::Cube(k) => (0..CORNERS).map(|i| k * CORNERS + i).collect(),
            Level::Circle(c) => vec![c],
            Level::Person(p) => vec![l.circle_of_person(p)],
        }
    }

    fn sum_back(&self, rows: &[Vec<i32>], circles: &[u32], weeks: usize) -> i64 {
        let n = rows.len();
        rows[n.saturating_sub(weeks)..]
            .iter()
            .map(|row| circles.iter().map(|&c| row[c as usize] as i64).sum::<i64>())
            .sum()
    }

    fn wealth_at(&self, circles: &[u32], week: usize) -> i64 {
        if week == 0 {
            return circles.len() as i64 * self.params.start_cash;
        }
        let row = &self.main.wealth[week - 1];
        circles.iter().map(|&c| row[c as usize] as i64).sum()
    }

    /// A place's measure: wealth now, revenue or profit over the last 4
    /// weeks, or growth of wealth over the last 13 weeks (permille).
    pub fn measure(&self, circles: &[u32], metric: Metric) -> i64 {
        let now = self.weeks();
        match metric {
            Metric::Wealth => self.wealth_at(circles, now),
            Metric::Revenue => self.sum_back(&self.main.revenue, circles, 4),
            Metric::Profit => self.sum_back(&self.main.profit, circles, 4),
            Metric::Growth => {
                let before = self.wealth_at(circles, now.saturating_sub(13));
                if before <= 0 {
                    0
                } else {
                    (self.wealth_at(circles, now) - before) * 1000 / before
                }
            }
        }
    }

    fn person_measure(&self, person: u32, metric: Metric) -> i64 {
        let p = person as usize;
        match metric {
            Metric::Wealth | Metric::Profit => self.main.savings[p],
            Metric::Revenue => self.main.paid_last[p],
            Metric::Growth => {
                let h = &self.main.person_savings;
                if h.len() < 14 {
                    return 0;
                }
                let before = h[h.len() - 14][p] as i64;
                if before <= 0 {
                    0
                } else {
                    (self.main.savings[p] - before) * 1000 / before
                }
            }
        }
    }

    fn show_measure(&self, metric: Metric, v: i64) -> String {
        match metric {
            Metric::Growth => pct(v),
            Metric::Wealth => self.held(v),
            _ => money(v),
        }
    }

    /// (place, measure) for every place of a level, best first.
    pub fn ranking(&self, level: RankLevel, metric: Metric) -> Vec<(u32, i64)> {
        let l = self.layout();
        let mut out: Vec<(u32, i64)> = match level {
            RankLevel::Rings => (0..RINGS)
                .map(|r| (r, self.measure(&self.circles_in(Level::Ring(r)), metric)))
                .collect(),
            RankLevel::Cubes => (0..l.all_cubes())
                .map(|k| (k, self.measure(&self.circles_in(Level::Cube(k)), metric)))
                .collect(),
            RankLevel::Circles => (0..l.circles())
                .map(|c| (c, self.measure(&[c], metric)))
                .collect(),
            RankLevel::People => (0..l.persons())
                .map(|p| (p, self.person_measure(p, metric)))
                .collect(),
        };
        out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        out
    }

    fn rank_of(&self, level: RankLevel, id: u32) -> usize {
        self.ranking(level, Metric::Wealth)
            .iter()
            .position(|&(i, _)| i == id)
            .unwrap_or(0)
            + 1
    }

    // ---------------------------------------------------------- names

    pub fn ring_name(&self, r: u32) -> String {
        fill(&self.text("name.ring"), &[("ring", (r + 1).to_string())])
    }
    pub fn cube_name(&self, k: u32) -> String {
        let l = self.layout();
        fill(
            &self.text("name.cube"),
            &[
                ("ring", (k / l.cubes + 1).to_string()),
                ("cube", (k % l.cubes + 1).to_string()),
            ],
        )
    }
    pub fn circle_name(&self, c: u32) -> String {
        let l = self.layout();
        fill(
            &self.text("name.circle"),
            &[
                ("ring", (l.ring_of(c) + 1).to_string()),
                ("cube", (l.cube_in_ring(c) + 1).to_string()),
                ("corner", (l.corner_of(c) + 1).to_string()),
            ],
        )
    }
    pub fn person_name(&self, p: u32) -> String {
        let l = self.layout();
        let c = l.circle_of_person(p);
        fill(
            &self.text("name.person"),
            &[
                ("ring", (l.ring_of(c) + 1).to_string()),
                ("cube", (l.cube_in_ring(c) + 1).to_string()),
                ("corner", (l.corner_of(c) + 1).to_string()),
                ("member", (p % l.people + 1).to_string()),
            ],
        )
    }
    fn place_name(&self, level: Level) -> String {
        match level {
            Level::World => self.text("name.world"),
            Level::Ring(r) => self.ring_name(r),
            Level::Cube(k) => self.cube_name(k),
            Level::Circle(c) => self.circle_name(c),
            Level::Person(p) => self.person_name(p),
        }
    }
    fn tier_label(&self, tier: i64) -> String {
        self.text(&format!("tier.{tier}"))
    }
    fn tier_short(&self, tier: i64) -> String {
        fill(&self.text("tier.short"), &[("n", tier.to_string())])
    }

    fn party(&self, tx: &Tx, end: u32) -> String {
        if end == OUTSIDE {
            self.text("name.outside")
        } else if end == SINK {
            match tx.kind {
                Kind::Production => self.text("name.suppliers"),
                _ => self.text("name.spending"),
            }
        } else if (tx.kind == Kind::Pay && end == tx.to) || (tx.kind == Kind::Consumption && end == tx.from) {
            fill(&self.text("name.members"), &[("circle", self.circle_name(end))])
        } else {
            self.circle_name(end)
        }
    }

    fn action(&self, name: &str, value: impl ToString, key: &str) -> Action {
        Action {
            name: name.into(),
            value: value.to_string(),
            label: self.text(key),
            current: false,
            random: false,
        }
    }

    fn kv(&self, key: &str, value: String) -> [String; 2] {
        [self.text(key), value]
    }

    // ------------------------------------------------------- charts

    /// A line chart of several series over weeks 1..n, each with a class
    /// whose line pattern differs, and a legend.
    fn chart(&self, series: &[(Vec<i64>, &str, String)], title: String, as_pct: bool) -> Figure {
        let c = &self.conf;
        let (w, h, pad) = (c.chart_w, c.chart_h, c.chart_pad);
        let n = series.iter().map(|s| s.0.len()).max().unwrap_or(0);
        let mut shapes = Vec::new();
        let show = |v: i64| if as_pct { pct(v) } else { money(v) };
        let (mut lo, mut hi) = chart_range(series);
        if as_pct {
            lo = lo.max(0);
            hi = hi.min(1000);
        }
        let left = pad * 3;
        let right = w - pad;
        let top = pad / 2;
        let bottom = h - pad;
        let legend_row = pad * 3 / 4;
        shapes.push(line(left, bottom, right, bottom, "axis"));
        shapes.push(line(left, top, left, bottom, "axis"));
        shapes.push(label(left - 6, top + 4, show(hi), "axis-label end"));
        shapes.push(label(left - 6, bottom, show(lo), "axis-label end"));
        if n > 0 {
            shapes.push(label(
                left,
                bottom + pad * 2 / 3,
                fill(&self.text("chart.week"), &[("n", "1".into())]),
                "axis-label",
            ));
            shapes.push(label(
                right,
                bottom + pad * 2 / 3,
                fill(&self.text("chart.week"), &[("n", n.to_string())]),
                "axis-label end",
            ));
        }
        let points = c.chart_points as usize;
        for (i, (values, cls, name)) in series.iter().enumerate() {
            let len = values.len();
            if len == 0 {
                continue;
            }
            let stride = len.div_ceil(points).max(1);
            let mut pts = Vec::new();
            let mut j = stride - 1;
            loop {
                let jj = j.min(len - 1);
                let x = left + (right - left) * jj as i64 / (n.max(2) - 1) as i64;
                let y = bottom - (bottom - top) * (values[jj] - lo) / (hi - lo);
                pts.push(format!("{x},{y}"));
                if jj == len - 1 {
                    break;
                }
                j += stride;
            }
            if pts.len() == 1 {
                pts.push(pts[0].clone());
            }
            shapes.push(Shape {
                k: "polyline",
                cls: format!("series {cls}"),
                pts: pts.join(" "),
                tip: name.clone(),
                ..Shape::default()
            });
            let ly = h + i as i64 * legend_row;
            shapes.push(line(left, ly, left + 28, ly, &format!("series {cls}")));
            shapes.push(label(left + 36, ly + 4, name.clone(), "legend"));
        }
        let full = h + series.len() as i64 * legend_row;
        Figure {
            view: format!("0 0 {w} {full}"),
            label: title,
            shapes,
        }
    }

    fn wealth_series(&self, circles: &[u32]) -> Vec<i64> {
        self.main
            .wealth
            .iter()
            .map(|row| circles.iter().map(|&c| row[c as usize] as i64).sum())
            .collect()
    }

    /// A holding of the main run, in coins or as a share of all its money
    /// (T3).
    pub fn held(&self, v: i64) -> String {
        if self.view.shares {
            share_text(millionths(v, self.main.money_held()))
        } else {
            money(v)
        }
    }

    /// A chart of holdings: in coins, or each week as millionths of that
    /// week's money in the series' own run, with the axis read as shares
    /// (T3). `totals[i]` is that money, week by week, for series `i`.
    fn held_chart(&self, series: &[(Vec<i64>, &str, String)], totals: &[Vec<i64>], title: String) -> Figure {
        if !self.view.shares {
            return self.chart(series, title, false);
        }
        let shares: Vec<(Vec<i64>, &str, String)> = series
            .iter()
            .zip(totals)
            .map(|((v, cls, name), t)| {
                let s = v.iter().zip(t).map(|(&x, &w)| millionths(x, w)).collect();
                (s, *cls, name.clone())
            })
            .collect();
        let mut f = self.chart(&shares, title, false);
        let (lo, hi) = chart_range(&shares);
        let mut ends = f.shapes.iter_mut().filter(|sh| sh.cls == "axis-label end");
        if let Some(top) = ends.next() {
            top.text = share_text(hi);
        }
        if let Some(bottom) = ends.next() {
            bottom.text = share_text(lo);
        }
        f
    }

    /// Each week's money held in a run (the sum of circle wealth).
    fn money_series(w: &World) -> Vec<i64> {
        w.wealth
            .iter()
            .map(|row| row.iter().map(|&v| v as i64).sum())
            .collect()
    }
}

// ------------------------------------------------------------------ the ui

pub fn ui(s: &Session) -> Ui {
    let week = s.main.week;
    let speed = s.conf.speeds[s.speed];
    let week_label = if week == 0 {
        s.text("week.none")
    } else {
        fill(
            &s.text("week.label"),
            &[
                ("n", week.to_string()),
                ("year", ((week - 1) / 52 + 1).to_string()),
                ("week", ((week - 1) % 52 + 1).to_string()),
            ],
        )
    };
    let status = if s.playing {
        fill(&s.text("status.playing"), &[("n", speed[0].to_string())])
    } else {
        s.text("status.paused")
    };
    let mut controls = vec![
        if s.playing {
            s.action("pause", "", "control.pause")
        } else {
            s.action("play", "", "control.play")
        },
        s.action("step", "", "control.step"),
    ];
    for (i, sp) in s.conf.speeds.iter().enumerate() {
        controls.push(Action {
            name: "speed".into(),
            value: i.to_string(),
            label: fill(&s.text("control.speed"), &[("n", sp[0].to_string())]),
            current: i == s.speed,
            random: false,
        });
    }
    let mut new_seed = s.action("seed.random", "", "control.newseed");
    new_seed.random = true;
    controls.push(new_seed);
    for (value, key, on) in [
        ("shares", "control.shares", true),
        ("coins", "control.coins", false),
    ] {
        let mut a = s.action("units", value, key);
        a.current = s.view.shares == on;
        controls.push(a);
    }
    let fields = vec![
        Field {
            name: "jump".into(),
            label: s.text("field.jump"),
            value: week.to_string(),
            button: s.text("field.jump.go"),
        },
        Field {
            name: "seed".into(),
            label: s.text("field.seed"),
            value: s.seed_text.clone(),
            button: s.text("field.seed.go"),
        },
    ];
    let tabs = Tab::ALL
        .iter()
        .map(|t| Action {
            name: "tab".into(),
            value: t.key().into(),
            label: s.text(&format!("tab.{}", t.key())),
            current: *t == s.view.tab,
            random: false,
        })
        .collect();
    let (crumbs, figure, panels) = match s.view.tab {
        Tab::Look => look(s),
        Tab::Rank => (Vec::new(), None, rank(s)),
        Tab::Tx => (Vec::new(), None, transactions(s)),
        Tab::Founders => (Vec::new(), None, founders(s)),
        Tab::Observer => (Vec::new(), None, observer(s)),
        Tab::Trace => (Vec::new(), None, trace(s)),
        Tab::Results => (Vec::new(), None, results(s)),
        Tab::About => (Vec::new(), None, about(s)),
    };
    Ui {
        title: s.text("title"),
        week,
        week_label,
        status,
        playing: s.playing,
        tick_ms: speed[1],
        query: s.query(),
        message: s.message.clone(),
        controls,
        fields,
        tab: s.view.tab.key().into(),
        tabs,
        crumbs,
        figure,
        panels,
        hints: s.hints(),
    }
}

// --------------------------------------------------------------- look tab

fn look(s: &Session) -> (Vec<Action>, Option<Figure>, Vec<Panel>) {
    let l = s.layout();
    let level = s.view.level;
    let mut chain = vec![Level::World];
    let circle_of = |lv: Level| match lv {
        Level::Circle(c) => Some(c),
        Level::Person(p) => Some(l.circle_of_person(p)),
        _ => None,
    };
    let cube = match level {
        Level::Cube(k) => Some(k),
        _ => circle_of(level).map(|c| l.cube_of(c)),
    };
    let ring = match level {
        Level::Ring(r) => Some(r),
        _ => cube.map(|k| k / l.cubes),
    };
    if let Some(r) = ring {
        chain.push(Level::Ring(r));
    }
    if let Some(k) = cube {
        chain.push(Level::Cube(k));
    }
    if let Some(c) = circle_of(level) {
        chain.push(Level::Circle(c));
    }
    if let Level::Person(p) = level {
        chain.push(Level::Person(p));
    }
    let crumbs = chain
        .iter()
        .map(|&lv| Action {
            name: "look".into(),
            value: level_value(lv),
            label: s.place_name(lv),
            current: lv == level,
            random: false,
        })
        .collect();
    let tiers = s.tiers();
    let (figure, panels) = match level {
        Level::World => (world_map(s, &tiers), world_panels(s, &tiers)),
        Level::Ring(r) => (ring_map(s, r, &tiers), ring_panels(s, r, &tiers)),
        Level::Cube(k) => (cube_map(s, k, &tiers), cube_panels(s, k, &tiers)),
        Level::Circle(c) => (circle_map(s, c, &tiers), circle_panels(s, c, &tiers)),
        Level::Person(p) => {
            let mut panels = person_panels(s, p, &tiers);
            panels.push(Panel {
                id: "savings".into(),
                heading: s.text("chart.savings"),
                figure: Some(person_map(s, p)),
                ..Panel::default()
            });
            return (crumbs, None, panels);
        }
    };
    (crumbs, Some(figure), panels)
}

fn level_value(lv: Level) -> String {
    match lv {
        Level::World => "world".into(),
        Level::Ring(r) => format!("ring:{r}"),
        Level::Cube(k) => format!("cube:{k}"),
        Level::Circle(c) => format!("circle:{c}"),
        Level::Person(p) => format!("person:{p}"),
    }
}

fn map_frame(s: &Session, label: String, shapes: Vec<Shape>) -> Figure {
    Figure {
        view: format!("0 0 {} {}", s.conf.map_w, s.conf.map_h),
        label,
        shapes,
    }
}

/// The last week run's contact corner and contact cube, if a week has run.
fn contacts(s: &Session) -> Option<(u32, u32)> {
    let l = s.layout();
    if s.main.week == 0 {
        None
    } else {
        let w = s.main.week - 1;
        Some((l.contact_corner(w), l.contact_cube(w)))
    }
}

fn world_map(s: &Session, tiers: &Tiers) -> Figure {
    let l = s.layout();
    let c = &s.conf;
    let (cx, cy) = (c.map_w / 2, c.map_h / 2);
    let mut shapes = Vec::new();
    let active_cube = contacts(s).map(|x| x.1);
    for (a, b) in cube_edges() {
        let (x1, y1) = iso(cx, cy, c.world_scale, a);
        let (x2, y2) = iso(cx, cy, c.world_scale, b);
        shapes.push(with(
            line(x1, y1, x2, y2, "link top"),
            s.text("tip.toplink"),
            None,
        ));
    }
    for r in 0..RINGS {
        let (x, y) = iso(cx, cy, c.world_scale, r);
        let tier = tiers.ring[r as usize];
        shapes.push(with(
            dot(x, y, c.world_ring_r, &format!("ring-glyph t{tier}")),
            format!("{} · {}", s.ring_name(r), s.tier_label(tier)),
            act("look", format!("ring:{r}")),
        ));
        for k in 0..l.cubes {
            let gk = r * l.cubes + k;
            let (dx, dy) = polar(x, y, c.world_ring_r - c.world_dot_r - 4, k as i64, l.cubes as i64);
            let t = tiers.cube[gk as usize];
            let cls = if active_cube == Some(k) {
                format!("node t{t} contact")
            } else {
                format!("node t{t}")
            };
            shapes.push(with(
                dot(dx, dy, c.world_dot_r, &cls),
                format!("{} · {}", s.cube_name(gk), s.tier_label(t)),
                act("look", format!("cube:{gk}")),
            ));
            shapes.push(label(dx, dy + 4, t.to_string(), "node-text small"));
        }
        shapes.push(label(
            x,
            y + c.world_ring_r + c.label_gap,
            format!("{} · {}", s.ring_name(r), s.tier_short(tier)),
            "place-label",
        ));
    }
    map_frame(s, s.text("map.world"), shapes)
}

fn mini_cube(
    s: &Session,
    shapes: &mut Vec<Shape>,
    k: u32,
    x: i64,
    y: i64,
    tiers: &Tiers,
    contact: Option<u32>,
) {
    let c = &s.conf;
    for (a, b) in cube_edges() {
        let (x1, y1) = iso(x, y, c.ring_cube_scale, a);
        let (x2, y2) = iso(x, y, c.ring_cube_scale, b);
        shapes.push(line(x1, y1, x2, y2, "link cube"));
    }
    for corner in 0..CORNERS {
        let ci = k * CORNERS + corner;
        let (px, py) = iso(x, y, c.ring_cube_scale, corner);
        let t = tiers.circle[ci as usize];
        let cls = if contact == Some(corner) {
            format!("node t{t} contact")
        } else {
            format!("node t{t}")
        };
        shapes.push(with(
            dot(px, py, c.ring_dot_r, &cls),
            format!("{} · {}", s.circle_name(ci), s.tier_label(t)),
            act("look", format!("circle:{ci}")),
        ));
    }
}

fn ring_map(s: &Session, r: u32, tiers: &Tiers) -> Figure {
    let l = s.layout();
    let c = &s.conf;
    let (cx, cy) = (c.map_w / 2, c.map_h / 2);
    let mut shapes = Vec::new();
    let n = l.cubes as i64;
    let contact = contacts(s);
    if let Some((corner, _)) = contact {
        for k in 0..l.cubes {
            let k2 = (k + 1) % l.cubes;
            let (x1, y1) = polar(cx, cy, c.ring_r, k as i64, n);
            let (x2, y2) = polar(cx, cy, c.ring_r, k2 as i64, n);
            let (a1, b1) = iso(x1, y1, c.ring_cube_scale, corner);
            let (a2, b2) = iso(x2, y2, c.ring_cube_scale, corner);
            shapes.push(with(
                line(a1, b1, a2, b2, "link ring"),
                s.text("tip.ringlink"),
                None,
            ));
        }
    }
    for k in 0..l.cubes {
        let gk = r * l.cubes + k;
        let (x, y) = polar(cx, cy, c.ring_r, k as i64, n);
        let t = tiers.cube[gk as usize];
        shapes.push(with(
            dot(x, y, c.ring_cube_scale * 3 / 2, &format!("cube-glyph t{t}")),
            format!("{} · {}", s.cube_name(gk), s.tier_label(t)),
            act("look", format!("cube:{gk}")),
        ));
        mini_cube(s, &mut shapes, gk, x, y, tiers, contact.map(|x| x.0));
        let is_contact = contact.map(|x| x.1) == Some(k);
        let mut text = format!("{} · {}", s.cube_name(gk), s.tier_short(t));
        if is_contact {
            text = format!("{text} · {}", s.text("map.contactcube"));
        }
        shapes.push(with(
            label(
                x,
                y + c.ring_cube_scale * 3 / 2 + c.label_gap,
                text,
                "place-label",
            ),
            String::new(),
            act("look", format!("cube:{gk}")),
        ));
    }
    map_frame(s, fill(&s.text("map.ring"), &[("ring", s.ring_name(r))]), shapes)
}

fn flows_between(w: &World) -> BTreeMap<(u32, u32), i64> {
    let mut m = BTreeMap::new();
    for f in &w.flows {
        *m.entry((f.buyer, f.seller)).or_insert(0) += f.amount;
    }
    m
}

fn cube_map(s: &Session, k: u32, tiers: &Tiers) -> Figure {
    let l = s.layout();
    let c = &s.conf;
    let (cx, cy) = (c.map_w / 2, c.map_h / 2);
    let mut shapes = Vec::new();
    let flows = flows_between(s.w());
    for (a, b) in cube_edges() {
        let (x1, y1) = iso(cx, cy, c.cube_scale, a);
        let (x2, y2) = iso(cx, cy, c.cube_scale, b);
        let (ca, cb) = (k * CORNERS + a, k * CORNERS + b);
        let ab = flows.get(&(ca, cb)).copied().unwrap_or(0);
        let ba = flows.get(&(cb, ca)).copied().unwrap_or(0);
        let tip = fill(
            &s.text("tip.edge"),
            &[
                ("a", s.circle_name(ca)),
                ("b", s.circle_name(cb)),
                ("ab", money(ab)),
                ("ba", money(ba)),
            ],
        );
        shapes.push(with(line(x1, y1, x2, y2, "link cube wide"), tip.clone(), None));
        if s.main.week > 0 {
            shapes.push(with(
                label((x1 + x2) / 2, (y1 + y2) / 2 - 4, money(ab + ba), "edge-label"),
                tip,
                None,
            ));
        }
    }
    // Money between two corners that share no edge left the links: a
    // delegated purchase (T9). Drawn dashed, so the line style and the tip
    // say it, not a colour.
    for (&(pa, pb), &amount) in &flows {
        let (a, b) = (pa % CORNERS, pb % CORNERS);
        if pa / CORNERS != k || pb / CORNERS != k || (a ^ b).count_ones() == 1 || amount == 0 {
            continue;
        }
        let (x1, y1) = iso(cx, cy, c.cube_scale, a);
        let (x2, y2) = iso(cx, cy, c.cube_scale, b);
        let tip = fill(
            &s.text("tip.offlink"),
            &[
                ("a", s.circle_name(pa)),
                ("b", s.circle_name(pb)),
                ("ab", money(amount)),
            ],
        );
        shapes.push(with(line(x1, y1, x2, y2, "link offlink"), tip, None));
    }
    let contact = contacts(s);
    let ring = k / l.cubes;
    let kr = k % l.cubes;
    for corner in 0..CORNERS {
        let ci = k * CORNERS + corner;
        let (x, y) = iso(cx, cy, c.cube_scale, corner);
        let t = tiers.circle[ci as usize];
        if contact.map(|v| v.0) == Some(corner) {
            shapes.push(dot(x, y, c.cube_node_r + 7, "contact-ring"));
            // ring links leave the contact circle towards the neighbouring cubes
            let prev = ring * l.cubes + (kr + l.cubes - 1) % l.cubes;
            let next = ring * l.cubes + (kr + 1) % l.cubes;
            let side = if x < cx { -1 } else { 1 };
            for (j, other) in [prev, next].iter().enumerate() {
                let dy = (j as i64 * 2 - 1) * c.cube_node_r * 8 / 3;
                let (ex, ey) = (x + side * c.stub, y + dy);
                shapes.push(line(x, y, ex, ey, "link ring"));
                shapes.push(with(
                    label(
                        ex + side * 4,
                        ey + 4,
                        s.cube_name(*other),
                        if side < 0 { "stub-label end" } else { "stub-label" },
                    ),
                    s.text("tip.ringlink"),
                    act("look", format!("cube:{other}")),
                ));
            }
            if contact.map(|v| v.1) == Some(kr) {
                shapes.push(label(
                    x,
                    y - c.cube_node_r - c.label_gap / 2,
                    s.text("map.toplink"),
                    "stub-label mid",
                ));
            }
        }
        shapes.push(with(
            dot(x, y, c.cube_node_r, &format!("node t{t}")),
            format!("{} · {}", s.circle_name(ci), s.tier_label(t)),
            act("look", format!("circle:{ci}")),
        ));
        shapes.push(label(x, y + 5, s.tier_short(t), "node-text"));
        // labels sit outside the cube: left of the left face, right of the right one
        let (lx, cls) = if corner & 1 == 0 {
            (x - c.cube_node_r - 8, "place-label end")
        } else {
            (x + c.cube_node_r + 8, "place-label start")
        };
        shapes.push(label(lx, y - 2, s.circle_name(ci), cls));
        shapes.push(label(
            lx,
            y + c.label_gap - 2,
            s.held(s.main.wealth_of(ci)),
            &format!("{cls} small"),
        ));
    }
    map_frame(s, fill(&s.text("map.cube"), &[("cube", s.cube_name(k))]), shapes)
}

fn circle_map(s: &Session, ci: u32, tiers: &Tiers) -> Figure {
    let l = s.layout();
    let c = &s.conf;
    let (cx, cy) = (c.map_w / 2, c.map_h / 2);
    let mut shapes = Vec::new();
    let dri = if s.main.week == 0 {
        None
    } else {
        Some(l.dri_member(s.main.week - 1))
    };
    let n = l.people as i64;
    for m in 0..l.people {
        let (x, y) = polar(cx, cy, c.circle_r, m as i64, n);
        shapes.push(line(cx, cy, x, y, "spoke"));
    }
    shapes.push(dot(
        cx,
        cy,
        c.circle_hub_r,
        &format!("hub t{}", tiers.circle[ci as usize]),
    ));
    let w = s.w();
    let i = ci as usize;
    shapes.push(label(
        cx,
        cy - 8,
        fill(&s.text("map.price"), &[("n", money(w.price[i]))]),
        "hub-text",
    ));
    shapes.push(label(
        cx,
        cy + 12,
        fill(&s.text("map.stock"), &[("n", money(w.stock_of(ci)))]),
        "hub-text",
    ));
    for m in 0..l.people {
        let p = l.person(ci, m);
        let (x, y) = polar(cx, cy, c.circle_r, m as i64, n);
        let t = tiers.person[p as usize];
        let is_dri = dri == Some(m);
        let shape = if is_dri {
            square(x, y, c.circle_node_r, &format!("node t{t} dri"))
        } else {
            dot(x, y, c.circle_node_r, &format!("node t{t}"))
        };
        let tip = format!("{} · {}", s.person_name(p), s.tier_label(t));
        shapes.push(with(shape, tip, act("look", format!("person:{p}"))));
        shapes.push(label(x, y + 5, s.tier_short(t), "node-text"));
        let mut name = fill(&s.text("map.member"), &[("n", (m + 1).to_string())]);
        if is_dri {
            name = format!("{name} · {}", s.text("map.dri"));
        }
        shapes.push(label(x, y + c.circle_node_r + c.label_gap, name, "place-label"));
        shapes.push(label(
            x,
            y + c.circle_node_r + c.label_gap * 2,
            s.held(w.savings[p as usize]),
            "place-label small",
        ));
    }
    map_frame(
        s,
        fill(&s.text("map.circle"), &[("circle", s.circle_name(ci))]),
        shapes,
    )
}

fn person_map(s: &Session, p: u32) -> Figure {
    let series: Vec<i64> = s
        .main
        .person_savings
        .iter()
        .map(|row| row[p as usize] as i64)
        .collect();
    // the money held in each of the kept weeks, for shares
    let all = Session::money_series(&s.main);
    let kept = all[all.len() - series.len().min(all.len())..].to_vec();
    let mut f = s.held_chart(
        &[(series, "s-main", s.text("chart.savings"))],
        &[kept],
        fill(&s.text("map.person"), &[("person", s.person_name(p))]),
    );
    // the chart's own week numbers count from the start of the kept window
    if let Some(first) = f
        .shapes
        .iter_mut()
        .find(|sh| sh.cls == "axis-label" && sh.text.contains('1'))
    {
        let from = s.main.week as usize + 1 - s.main.person_savings.len().max(1);
        first.text = fill(&s.text("chart.week"), &[("n", from.to_string())]);
    }
    if let Some(last) = f.shapes.iter_mut().filter(|sh| sh.cls == "axis-label end").last() {
        last.text = fill(&s.text("chart.week"), &[("n", s.main.week.to_string())]);
    }
    f
}

fn rank_table(s: &Session, level: RankLevel, ids: &[u32], tiers: &Tiers) -> Table {
    let l = s.layout();
    let mut rows: Vec<(u32, i64)> = ids
        .iter()
        .map(|&id| {
            let circles = match level {
                RankLevel::Rings => s.circles_in(Level::Ring(id)),
                RankLevel::Cubes => s.circles_in(Level::Cube(id)),
                _ => vec![id],
            };
            (id, s.measure(&circles, Metric::Wealth))
        })
        .collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let body = rows
        .iter()
        .enumerate()
        .map(|(i, &(id, wealth))| {
            let (name, tier, value, circles) = match level {
                RankLevel::Rings => (
                    s.ring_name(id),
                    tiers.ring[id as usize],
                    format!("ring:{id}"),
                    s.circles_in(Level::Ring(id)),
                ),
                RankLevel::Cubes => (
                    s.cube_name(id),
                    tiers.cube[id as usize],
                    format!("cube:{id}"),
                    s.circles_in(Level::Cube(id)),
                ),
                _ => (
                    s.circle_name(id),
                    tiers.circle[id as usize],
                    format!("circle:{id}"),
                    vec![id],
                ),
            };
            let _ = l;
            Row {
                cells: vec![
                    (i + 1).to_string(),
                    name,
                    s.tier_label(tier),
                    s.held(wealth),
                    money(s.measure(&circles, Metric::Revenue)),
                    money(s.measure(&circles, Metric::Profit)),
                    pct(s.measure(&circles, Metric::Growth)),
                ],
                act: act("look", value),
                cls: format!("t{tier}"),
            }
        })
        .collect();
    Table {
        cols: [
            "col.rank",
            "col.name",
            "col.tier",
            "col.wealth",
            "col.revenue",
            "col.profit",
            "col.growth",
        ]
        .iter()
        .map(|k| s.text(k))
        .collect(),
        rows: body,
        pager: Vec::new(),
        note: String::new(),
    }
}

fn week_panel(s: &Session, w: &World) -> Panel {
    let t = w.totals.last().copied().unwrap_or_default();
    let cw: Vec<i64> = (0..s.layout().circles()).map(|c| w.wealth_of(c)).collect();
    Panel {
        id: "week".into(),
        heading: s.text("panel.week"),
        kv: vec![
            s.kv("kv.money", money(w.money_held())),
            s.kv("kv.gini", decimal(stats::gini(&cw))),
            s.kv("kv.outside", money(t.outside_in)),
            s.kv("kv.production", money(t.production)),
            s.kv("kv.consumption", money(t.consumption)),
            s.kv(
                "kv.required",
                fill(
                    &s.text(if s.params.delegation() {
                        "kv.required.value.delegation"
                    } else {
                        "kv.required.value"
                    }),
                    &[
                        ("done", money(t.discharged as i64)),
                        ("delegated", money(t.delegated as i64)),
                        ("short", money(t.short as i64)),
                        ("violated", money(t.violated as i64)),
                    ],
                ),
            ),
            s.kv(
                "kv.optional",
                fill(
                    &s.text("kv.optional.value"),
                    &[
                        ("n", money(t.optional_count as i64)),
                        ("money", money(t.optional_money)),
                    ],
                ),
            ),
            s.kv("kv.priceschanged", money(t.prices_changed as i64)),
            s.kv("kv.ledger", s.text(if w.ledger_holds() { "yes" } else { "no" })),
        ],
        ..Panel::default()
    }
}

fn world_panels(s: &Session, tiers: &Tiers) -> Vec<Panel> {
    let all: Vec<u32> = (0..RINGS).collect();
    let circles = s.circles_in(Level::World);
    vec![
        Panel {
            id: "guide".into(),
            text: vec![s.text("guide.world")],
            ..Panel::default()
        },
        week_panel(s, s.w()),
        Panel {
            id: "rings".into(),
            heading: s.text("panel.rings"),
            table: Some(rank_table(s, RankLevel::Rings, &all, tiers)),
            ..Panel::default()
        },
        Panel {
            id: "wealth".into(),
            heading: s.text("panel.wealthchart"),
            figure: Some(s.chart(
                &[(s.wealth_series(&circles), "s-main", s.text("chart.wealth"))],
                s.text("panel.wealthchart"),
                false,
            )),
            ..Panel::default()
        },
    ]
}

fn ring_panels(s: &Session, r: u32, tiers: &Tiers) -> Vec<Panel> {
    let l = s.layout();
    let circles = s.circles_in(Level::Ring(r));
    let cubes: Vec<u32> = (0..l.cubes).map(|k| r * l.cubes + k).collect();
    let contact = contacts(s)
        .map(|(_, k)| s.cube_name(r * l.cubes + k))
        .unwrap_or_else(|| s.text("none"));
    vec![
        Panel {
            id: "place".into(),
            heading: s.ring_name(r),
            kv: vec![
                s.kv("kv.tier", s.tier_label(tiers.ring[r as usize])),
                s.kv(
                    "kv.rank",
                    fill(
                        &s.text("kv.rank.value"),
                        &[
                            ("n", s.rank_of(RankLevel::Rings, r).to_string()),
                            ("of", RINGS.to_string()),
                        ],
                    ),
                ),
                s.kv("kv.wealth", s.held(s.measure(&circles, Metric::Wealth))),
                s.kv("kv.revenue4", money(s.measure(&circles, Metric::Revenue))),
                s.kv("kv.profit4", money(s.measure(&circles, Metric::Profit))),
                s.kv("kv.growth13", pct(s.measure(&circles, Metric::Growth))),
                s.kv("kv.contactcube", contact),
            ],
            ..Panel::default()
        },
        Panel {
            id: "cubes".into(),
            heading: s.text("panel.cubes"),
            table: Some(rank_table(s, RankLevel::Cubes, &cubes, tiers)),
            ..Panel::default()
        },
        Panel {
            id: "wealth".into(),
            heading: s.text("panel.wealthchart"),
            figure: Some(s.held_chart(
                &[(s.wealth_series(&circles), "s-main", s.text("chart.wealth"))],
                &[Session::money_series(&s.main)],
                s.text("panel.wealthchart"),
            )),
            ..Panel::default()
        },
    ]
}

fn cube_panels(s: &Session, k: u32, tiers: &Tiers) -> Vec<Panel> {
    let w = s.w();
    let circles = s.circles_in(Level::Cube(k));
    let ki = k as usize;
    let spent: i64 = w
        .txs
        .back()
        .map(|txs| {
            txs.iter()
                .filter(|t| t.kind == Kind::Outside && t.to / CORNERS == k)
                .map(|t| t.amount)
                .sum()
        })
        .unwrap_or(0);
    let contact = contacts(s)
        .map(|(corner, _)| s.circle_name(k * CORNERS + corner))
        .unwrap_or_else(|| s.text("none"));
    vec![
        Panel {
            id: "place".into(),
            heading: s.cube_name(k),
            kv: vec![
                s.kv("kv.tier", s.tier_label(tiers.cube[ki])),
                s.kv(
                    "kv.rank",
                    fill(
                        &s.text("kv.rank.value"),
                        &[
                            ("n", s.rank_of(RankLevel::Cubes, k).to_string()),
                            ("of", s.layout().all_cubes().to_string()),
                        ],
                    ),
                ),
                s.kv("kv.wealth", s.held(s.measure(&circles, Metric::Wealth))),
                s.kv("kv.revenue4", money(s.measure(&circles, Metric::Revenue))),
                s.kv("kv.growth13", pct(s.measure(&circles, Metric::Growth))),
                s.kv("kv.mainproduct", money(w.main_product[ki])),
                s.kv("kv.taste", money(w.taste[ki])),
                s.kv("kv.reference", money(w.reference[ki])),
                s.kv(
                    "kv.budget",
                    fill(
                        &s.text("kv.budget.value"),
                        &[("spent", money(spent)), ("budget", money(w.params.budget))],
                    ),
                ),
                s.kv("kv.contactcircle", contact),
            ],
            ..Panel::default()
        },
        Panel {
            id: "circles".into(),
            heading: s.text("panel.circles"),
            table: Some(rank_table(s, RankLevel::Circles, &circles, tiers)),
            ..Panel::default()
        },
        Panel {
            id: "wealth".into(),
            heading: s.text("panel.wealthchart"),
            figure: Some(s.held_chart(
                &[(s.wealth_series(&circles), "s-main", s.text("chart.wealth"))],
                &[Session::money_series(&s.main)],
                s.text("panel.wealthchart"),
            )),
            ..Panel::default()
        },
    ]
}

fn status_text(s: &Session, st: Status) -> String {
    s.text(match st {
        Status::Discharged => "status.discharged",
        Status::Short => "status.short",
        Status::Violated => "status.violated",
        Status::Released => "status.released",
        Status::Delegated => "status.delegated",
        Status::Plain => "status.plain",
    })
}

fn circle_panels(s: &Session, ci: u32, tiers: &Tiers) -> Vec<Panel> {
    let l = s.layout();
    let w = s.w();
    let i = ci as usize;
    let k = l.cube_of(ci) as usize;
    let dist = (w.variant[i] - w.taste[k]).abs();
    let appeal = crate::econ::appeal(
        w.quality[i],
        w.variant[i],
        w.taste[k],
        w.params.radius,
        w.params.appeal_floor,
    );
    let savings: i64 = (0..l.people).map(|m| w.savings[l.person(ci, m) as usize]).sum();
    let resale: i64 = w.lots[i].iter().map(|x| x.units).sum();
    let last = |rows: &Vec<Vec<i32>>| rows.last().map(|r| r[i] as i64).unwrap_or(0);
    let dri = if w.week == 0 {
        s.text("none")
    } else {
        s.person_name(w.dri(ci, w.week - 1))
    };
    let founders = s.params.founders == ci && s.params.founders_strength > 0;
    let mut kv = vec![
        s.kv("kv.tier", s.tier_label(tiers.circle[i])),
        s.kv(
            "kv.rank",
            fill(
                &s.text("kv.rank.value"),
                &[
                    ("n", s.rank_of(RankLevel::Circles, ci).to_string()),
                    ("of", l.circles().to_string()),
                ],
            ),
        ),
        s.kv("kv.dri", dri),
        s.kv("kv.wealth", s.held(w.wealth_of(ci))),
        s.kv("kv.cash", s.held(w.cash[i])),
        s.kv("kv.savings", s.held(savings)),
        s.kv("kv.price", money(w.price[i])),
        s.kv("kv.cost", money(w.cost[i])),
        s.kv("kv.reference", money(w.reference[k])),
        s.kv("kv.own", money(w.own[i])),
        s.kv(
            "kv.resale",
            fill(
                &s.text("kv.resale.value"),
                &[("units", money(resale)), ("sources", w.lots[i].len().to_string())],
            ),
        ),
        s.kv("kv.quality", money(w.quality[i])),
        s.kv(
            "kv.variant",
            fill(
                &s.text("kv.variant.value"),
                &[("v", money(w.variant[i])), ("d", money(dist))],
            ),
        ),
        s.kv("kv.appeal", money(appeal)),
        s.kv("kv.visibility", pct(w.visibility[i])),
        s.kv("kv.sellthrough", pct(w.sell_through(ci))),
        s.kv("kv.revenue1", money(last(&w.revenue))),
        s.kv("kv.profit1", money(last(&w.profit))),
    ];
    if founders {
        kv.insert(0, s.kv("kv.founders", s.text("yes")));
    }
    let mut actions = Vec::new();
    if s.opened.contains(&ci) {
        actions.push(s.action("ledger.close", ci, "action.ledger.close"));
    } else if s.opened.len() < MAX_OPENED {
        actions.push(s.action("ledger.open", ci, "action.ledger.open"));
    }
    if !founders {
        actions.push(s.action("founders.place", ci, "action.founders.here"));
    }
    actions.push(s.action("tx.show", format!("circle:{ci}"), "action.tx"));

    let members = Table {
        cols: ["col.name", "col.role", "col.skill", "col.savings", "col.pay"]
            .iter()
            .map(|k| s.text(k))
            .collect(),
        rows: (0..l.people)
            .map(|m| {
                let p = l.person(ci, m);
                let role = if w.week > 0 && l.dri_member(w.week - 1) == m {
                    s.text("map.dri")
                } else {
                    s.text("role.member")
                };
                Row {
                    cells: vec![
                        s.person_name(p),
                        role,
                        money(w.skill[p as usize]),
                        s.held(w.savings[p as usize]),
                        money(w.paid_last[p as usize]),
                    ],
                    act: act("look", format!("person:{p}")),
                    cls: format!("t{}", tiers.person[p as usize]),
                }
            })
            .collect(),
        pager: Vec::new(),
        note: String::new(),
    };
    let commitments = Table {
        cols: ["col.buyer", "col.seller", "col.units", "col.price", "col.status"]
            .iter()
            .map(|k| s.text(k))
            .collect(),
        rows: w
            .commitments
            .iter()
            .filter(|c| c.buyer == ci || c.seller == ci)
            .map(|c| {
                let other = if c.buyer == ci { c.seller } else { c.buyer };
                Row {
                    cells: vec![
                        s.circle_name(c.buyer),
                        s.circle_name(c.seller),
                        money(c.units),
                        money(c.price),
                        status_text(s, c.status),
                    ],
                    act: act("look", format!("circle:{other}")),
                    cls: if c.status == Status::Violated {
                        "bad".into()
                    } else {
                        String::new()
                    },
                }
            })
            .collect(),
        pager: Vec::new(),
        note: s.text("note.commitments"),
    };
    let lots = Table {
        cols: ["col.source", "col.units"].iter().map(|k| s.text(k)).collect(),
        rows: w.lots[i]
            .iter()
            .map(|lot| Row {
                cells: vec![s.circle_name(lot.source), money(lot.units)],
                act: act("look", format!("circle:{}", lot.source)),
                cls: String::new(),
            })
            .collect(),
        pager: Vec::new(),
        note: if w.lots[i].is_empty() {
            s.text("note.lots.none")
        } else {
            String::new()
        },
    };
    let control_series: Vec<i64> = s.control.wealth.iter().map(|row| row[i] as i64).collect();
    vec![
        Panel {
            id: "place".into(),
            heading: s.circle_name(ci),
            kv,
            actions,
            ..Panel::default()
        },
        Panel {
            id: "members".into(),
            heading: s.text("panel.members"),
            table: Some(members),
            ..Panel::default()
        },
        Panel {
            id: "commitments".into(),
            heading: s.text("panel.commitments"),
            table: Some(commitments),
            ..Panel::default()
        },
        Panel {
            id: "lots".into(),
            heading: s.text("panel.lots"),
            table: Some(lots),
            ..Panel::default()
        },
        Panel {
            id: "wealth".into(),
            heading: s.text("panel.wealthchart"),
            figure: Some(s.held_chart(
                &[
                    (s.wealth_series(&[ci]), "s-main", s.text("chart.thisrun")),
                    (control_series, "s-control", s.text("chart.control")),
                ],
                &[Session::money_series(&s.main), Session::money_series(&s.control)],
                s.text("panel.wealthchart"),
            )),
            ..Panel::default()
        },
    ]
}

fn person_panels(s: &Session, p: u32, tiers: &Tiers) -> Vec<Panel> {
    let l = s.layout();
    let w = s.w();
    let ci = l.circle_of_person(p);
    let m = p % l.people;
    let next = (m + l.people - w.week % l.people) % l.people;
    let founder = s.params.founders == ci && s.params.founders_strength > 0;
    let rank = s
        .ranking(RankLevel::People, Metric::Wealth)
        .iter()
        .position(|&(id, _)| id == p)
        .unwrap_or(0)
        + 1;
    vec![Panel {
        id: "place".into(),
        heading: s.person_name(p),
        kv: vec![
            s.kv("kv.circle", s.circle_name(ci)),
            s.kv("kv.tier", s.tier_label(tiers.person[p as usize])),
            s.kv(
                "kv.rank",
                fill(
                    &s.text("kv.rank.value"),
                    &[("n", rank.to_string()), ("of", l.persons().to_string())],
                ),
            ),
            s.kv("kv.skill", money(w.skill[p as usize])),
            s.kv("kv.personsavings", s.held(w.savings[p as usize])),
            s.kv("kv.pay", money(w.paid_last[p as usize])),
            s.kv(
                "kv.nextdri",
                if next == 0 {
                    s.text("dri.next.now")
                } else {
                    fill(&s.text("dri.next"), &[("n", (next + 1).to_string())])
                },
            ),
            s.kv("kv.founder", s.text(if founder { "yes" } else { "no" })),
        ],
        actions: vec![s.action("look", format!("circle:{ci}"), "action.backtocircle")],
        ..Panel::default()
    }]
}

// --------------------------------------------------------------- rankings

fn pager(s: &Session, name: &str, page: usize, total: usize) -> Vec<Action> {
    let rows = s.conf.rows as usize;
    let pages = total.div_ceil(rows).max(1);
    let mut out = Vec::new();
    if page > 0 {
        out.push(s.action(name, page - 1, "pager.prev"));
    }
    out.push(Action {
        name: name.into(),
        value: page.to_string(),
        label: fill(
            &s.text("pager.page"),
            &[("n", (page + 1).to_string()), ("of", pages.to_string())],
        ),
        current: true,
        random: false,
    });
    if page + 1 < pages {
        out.push(s.action(name, page + 1, "pager.next"));
    }
    out
}

fn rank(s: &Session) -> Vec<Panel> {
    let v = &s.view;
    let tiers = s.tiers();
    let levels = [
        (RankLevel::Rings, "rings"),
        (RankLevel::Cubes, "cubes"),
        (RankLevel::Circles, "circles"),
        (RankLevel::People, "people"),
    ];
    let metrics = [
        (Metric::Wealth, "wealth"),
        (Metric::Revenue, "revenue"),
        (Metric::Profit, "profit"),
        (Metric::Growth, "growth"),
    ];
    let mut actions: Vec<Action> = levels
        .iter()
        .map(|(lv, key)| Action {
            current: *lv == v.rank_level,
            ..s.action("rank.level", key, &format!("rank.level.{key}"))
        })
        .collect();
    actions.extend(metrics.iter().map(|(m, key)| Action {
        current: *m == v.metric,
        ..s.action("rank.metric", key, &format!("rank.metric.{key}"))
    }));
    let all = s.ranking(v.rank_level, v.metric);
    let rows = s.conf.rows as usize;
    let page = v.rank_page.min(all.len().saturating_sub(1) / rows);
    let metric_key = metrics
        .iter()
        .find(|m| m.0 == v.metric)
        .map(|m| m.1)
        .unwrap_or("wealth");
    let body = all
        .iter()
        .enumerate()
        .skip(page * rows)
        .take(rows)
        .map(|(i, &(id, value))| {
            let (name, tier, look) = match v.rank_level {
                RankLevel::Rings => (s.ring_name(id), tiers.ring[id as usize], format!("ring:{id}")),
                RankLevel::Cubes => (s.cube_name(id), tiers.cube[id as usize], format!("cube:{id}")),
                RankLevel::Circles => (
                    s.circle_name(id),
                    tiers.circle[id as usize],
                    format!("circle:{id}"),
                ),
                RankLevel::People => (
                    s.person_name(id),
                    tiers.person[id as usize],
                    format!("person:{id}"),
                ),
            };
            let founders = v.rank_level == RankLevel::Circles
                && id == s.params.founders
                && s.params.founders_strength > 0;
            Row {
                cells: vec![
                    (i + 1).to_string(),
                    if founders {
                        fill(&s.text("name.founders"), &[("name", name)])
                    } else {
                        name
                    },
                    s.tier_label(tier),
                    s.show_measure(v.metric, value),
                ],
                act: act("look", look),
                cls: format!("t{tier}"),
            }
        })
        .collect();
    let people = v.rank_level == RankLevel::People;
    let metric_col = if people {
        s.text(&format!("rank.person.{metric_key}"))
    } else {
        s.text(&format!("rank.metric.{metric_key}"))
    };
    vec![
        Panel {
            id: "rank-guide".into(),
            heading: s.text("panel.rank"),
            text: vec![s.text("guide.rank")],
            actions,
            ..Panel::default()
        },
        Panel {
            id: "ranking".into(),
            wide: true,
            table: Some(Table {
                cols: vec![
                    s.text("col.rank"),
                    s.text("col.name"),
                    s.text("col.tier"),
                    metric_col,
                ],
                rows: body,
                pager: pager(s, "rank.page", page, all.len()),
                note: if people {
                    s.text("note.rank.people")
                } else {
                    String::new()
                },
            }),
            ..Panel::default()
        },
    ]
}

// ----------------------------------------------------------- transactions

fn focus_circles(s: &Session) -> Option<Vec<u32>> {
    match s.view.level {
        Level::World => None,
        lv => Some(s.circles_in(lv)),
    }
}

fn transactions(s: &Session) -> Vec<Panel> {
    let v = &s.view;
    let w = s.w();
    let mut actions = vec![Action {
        current: v.tx_kind.is_none(),
        ..s.action("tx.kind", "all", "tx.kind.all")
    }];
    for k in Kind::ALL {
        actions.push(Action {
            current: v.tx_kind == Some(k),
            ..s.action("tx.kind", k.key(), &format!("kind.{}", k.key()))
        });
    }
    actions.push(Action {
        current: !v.tx_all_weeks,
        ..s.action("tx.weeks", "last", "tx.weeks.last")
    });
    actions.push(Action {
        current: v.tx_all_weeks,
        ..s.action("tx.weeks", "all", "tx.weeks.all")
    });
    let focus = focus_circles(s);
    let place = s.place_name(s.view.level);
    if focus.is_some() {
        actions.push(Action {
            current: !v.tx_focus,
            ..s.action("tx.focus", "off", "tx.focus.off")
        });
        actions.push(Action {
            current: v.tx_focus,
            label: fill(&s.text("tx.focus.on"), &[("place", place.clone())]),
            ..s.action("tx.focus", "on", "tx.focus.on")
        });
    }
    let scope: Option<Vec<u32>> = if v.tx_focus { focus } else { None };
    let touches = |t: &Tx| match &scope {
        None => true,
        Some(cs) => cs.contains(&t.from) || cs.contains(&t.to),
    };
    let weeks: Vec<&Vec<Tx>> = if v.tx_all_weeks {
        w.txs.iter().rev().collect()
    } else {
        w.txs.back().into_iter().collect()
    };
    let chosen: Vec<&Tx> = weeks
        .into_iter()
        .flat_map(|txs| txs.iter())
        .filter(|t| v.tx_kind.is_none_or(|k| t.kind == k))
        .filter(|t| touches(t))
        .collect();
    let rows = s.conf.rows as usize;
    let page = v.tx_page.min(chosen.len().saturating_sub(1) / rows);
    let total_amount: i64 = chosen.iter().map(|t| t.amount).sum();
    let body = chosen
        .iter()
        .skip(page * rows)
        .take(rows)
        .map(|t| {
            let target = if t.to < SINK && scope.as_ref().is_none_or(|cs| !cs.contains(&t.to)) {
                t.to
            } else if t.from < SINK {
                t.from
            } else {
                t.to
            };
            let note = match t.kind {
                Kind::Outside => fill(&s.text("tx.product"), &[("circle", s.circle_name(t.source))]),
                Kind::Required => status_text(s, t.status),
                _ => String::new(),
            };
            Row {
                cells: vec![
                    (t.week + 1).to_string(),
                    s.text(&format!("kind.{}", t.kind.key())),
                    s.party(t, t.from),
                    s.party(t, t.to),
                    if t.units > 0 {
                        money(t.units)
                    } else {
                        String::new()
                    },
                    money(t.amount),
                    note,
                ],
                act: if target < SINK {
                    act("look", format!("circle:{target}"))
                } else {
                    None
                },
                cls: if t.status == Status::Violated {
                    "bad".into()
                } else {
                    String::new()
                },
            }
        })
        .collect();
    vec![
        Panel {
            id: "tx-guide".into(),
            heading: s.text("panel.tx"),
            text: vec![s.text("guide.tx")],
            actions,
            ..Panel::default()
        },
        Panel {
            id: "tx".into(),
            wide: true,
            table: Some(Table {
                cols: [
                    "col.week",
                    "col.kind",
                    "col.from",
                    "col.to",
                    "col.units",
                    "col.amount",
                    "col.note",
                ]
                .iter()
                .map(|k| s.text(k))
                .collect(),
                rows: body,
                pager: pager(s, "tx.page", page, chosen.len()),
                note: fill(
                    &s.text("note.tx"),
                    &[("n", money(chosen.len() as i64)), ("money", money(total_amount))],
                ),
            }),
            ..Panel::default()
        },
    ]
}

// --------------------------------------------------------------- founders

fn founders(s: &Session) -> Vec<Panel> {
    let f = s.params.founders;
    let l = s.layout();
    let n = l.circles() as i64;
    let average = 1000 * 1000 / n; // thousandths of a permille: share of one circle in n
    let shares = |w: &World| -> Vec<i64> { (1..=w.wealth.len()).map(|wk| w.share_of_fine(f, wk)).collect() };
    let main = shares(&s.main);
    let control = shares(&s.control);
    let fine = |v: i64| pct_fine(v);
    let mut rows = Vec::new();
    for year in [1usize, 5, 10] {
        let wk = year * 52;
        if wk <= main.len() {
            rows.push(Row {
                cells: vec![
                    fill(&s.text("founders.year"), &[("n", year.to_string())]),
                    fine(main[wk - 1]),
                    fine(control[wk - 1]),
                    fine(average),
                    ratio(main[wk - 1], control[wk - 1]),
                ],
                act: None,
                cls: String::new(),
            });
        }
    }
    if let (Some(&m), Some(&c)) = (main.last(), control.last()) {
        rows.push(Row {
            cells: vec![
                s.text("founders.now"),
                fine(m),
                fine(c),
                fine(average),
                ratio(m, c),
            ],
            act: None,
            cls: "now".into(),
        });
    }
    let strengths = [0i64, 200, 400, 800];
    let mut actions: Vec<Action> = strengths
        .iter()
        .map(|&v| Action {
            current: s.params.founders_strength == v,
            label: fill(&s.text("founders.strength"), &[("n", pct(v))]),
            ..s.action("founders.strength", v, "founders.strength")
        })
        .collect();
    actions.push(s.action("look", format!("circle:{f}"), "action.founders.look"));
    let avg_series = vec![average; main.len()];
    vec![
        Panel {
            id: "founders-guide".into(),
            heading: s.text("panel.founders"),
            text: vec![s.text("guide.founders"), s.text("guide.founders.move")],
            kv: vec![
                s.kv("kv.founderscircle", s.circle_name(f)),
                s.kv("kv.strength", pct(s.params.founders_strength)),
                s.kv(
                    "kv.rank",
                    fill(
                        &s.text("kv.rank.value"),
                        &[
                            ("n", s.rank_of(RankLevel::Circles, f).to_string()),
                            ("of", l.circles().to_string()),
                        ],
                    ),
                ),
            ],
            actions,
            ..Panel::default()
        },
        Panel {
            id: "founders-table".into(),
            wide: true,
            heading: s.text("panel.founders.share"),
            table: Some(Table {
                cols: [
                    "col.when",
                    "col.thisrun",
                    "col.control",
                    "col.average",
                    "col.ratio",
                ]
                .iter()
                .map(|k| s.text(k))
                .collect(),
                rows,
                pager: Vec::new(),
                note: s.text("note.founders"),
            }),
            ..Panel::default()
        },
        Panel {
            id: "founders-chart".into(),
            wide: true,
            heading: s.text("panel.founders.chart"),
            figure: Some(s.chart_fine(
                &[
                    (main, "s-main", s.text("chart.thisrun")),
                    (control, "s-control", s.text("chart.control")),
                    (avg_series, "s-average", s.text("chart.average")),
                ],
                s.text("panel.founders.chart"),
            )),
            ..Panel::default()
        },
    ]
}

/// Millionths as a percentage to three significant figures, with at most
/// four decimal places: 123,456 is 12.3%, 1,950 is 0.195%, 47 is 0.0047%.
pub fn share_text(millionths: i64) -> String {
    let sign = if millionths < 0 { "-" } else { "" };
    let a = millionths.abs();
    // millionths are ten-thousandths of a percent
    let places: u32 = if a >= 100_000 {
        1
    } else if a >= 10_000 {
        2
    } else if a >= 1_000 {
        3
    } else {
        4
    };
    let unit = 10_i64.pow(4 - places);
    let v = (a + unit / 2) / unit;
    let scale = 10_i64.pow(places);
    format!(
        "{sign}{}.{:0width$}%",
        v / scale,
        v % scale,
        width = places as usize
    )
}

/// `part` as millionths of `whole` (0 when the whole is 0).
pub fn millionths(part: i64, whole: i64) -> i64 {
    if whole <= 0 {
        0
    } else {
        part * 1_000_000 / whole
    }
}

/// Thousandths of a permille (millionths) as a percentage with two places.
fn pct_fine(v: i64) -> String {
    let a = v.abs() / 100;
    let sign = if v < 0 { "-" } else { "" };
    format!("{sign}{}.{:02}%", a / 100, a % 100)
}

/// `a / b` as "x.xx times".
fn ratio(a: i64, b: i64) -> String {
    if b <= 0 {
        "-".into()
    } else {
        format!("{}×", decimal(a * 1000 / b))
    }
}

impl World {
    /// A circle's share of all wealth after `week` weeks, in millionths.
    pub fn share_of_fine(&self, circle: u32, week: usize) -> i64 {
        if week == 0 || week > self.wealth.len() {
            return 0;
        }
        let row = &self.wealth[week - 1];
        let total: i64 = row.iter().map(|&v| v as i64).sum();
        if total <= 0 {
            0
        } else {
            row[circle as usize] as i64 * 1_000_000 / total
        }
    }
}

impl Session {
    fn chart_fine(&self, series: &[(Vec<i64>, &str, String)], title: String) -> Figure {
        let mut f = self.chart(series, title, false);
        let (lo, hi) = chart_range(series);
        let mut ends = f.shapes.iter_mut().filter(|sh| sh.cls == "axis-label end");
        if let Some(top) = ends.next() {
            top.text = pct_fine(hi);
        }
        if let Some(bottom) = ends.next() {
            bottom.text = pct_fine(lo);
        }
        f
    }
}

// --------------------------------------------------------------- observer

/// The mean of one traceability measure over the last year of a run.
fn year_mean(v: &[crate::api::Scores], f: fn(&crate::api::Scores) -> i64) -> i64 {
    let tail: Vec<i64> = v.iter().rev().take(52).map(f).collect();
    if tail.is_empty() {
        0
    } else {
        tail.iter().sum::<i64>() / tail.len() as i64
    }
}

/// The Traceability tab (T4): how well the outside observer can tell where
/// resale money went, with required purchases and without.
fn trace(s: &Session) -> Vec<Panel> {
    let (m, u) = (&s.obs_main, &s.obs_unrequired);
    let row = |key: &str, a: String, b: String| Row {
        cells: vec![s.text(key), a, b],
        act: None,
        cls: String::new(),
    };
    let both = |f: fn(&crate::api::Scores) -> i64| (pct(year_mean(m, f)), pct(year_mean(u, f)));
    let bits = |v: &[crate::api::Scores]| {
        fill(
            &s.text("trace.bits"),
            &[
                ("bits", decimal(year_mean(v, |x| x.bits))),
                ("max", decimal(year_mean(v, |x| x.max_bits))),
            ],
        )
    };
    let (p1, p2) = both(|x| x.optional);
    let (a1, a2) = both(|x| x.attribution);
    let (c1, c2) = both(|x| x.chance);
    let (d1, d2) = both(|x| x.anonymity);
    let table = Table {
        cols: ["col.measure", "run.required", "run.unrequired"]
            .iter()
            .map(|k| s.text(k))
            .collect(),
        rows: vec![
            row("trace.placed", p1, p2),
            row("trace.guess", a1, a2),
            row("trace.chance", c1, c2),
            row("trace.uncertainty", bits(m), bits(u)),
            row("trace.anonymity", d1, d2),
        ],
        pager: Vec::new(),
        note: s.text("note.trace"),
    };
    let series = |f: fn(&crate::api::Scores) -> i64| {
        vec![
            (
                m.iter().map(f).collect::<Vec<i64>>(),
                "s-main",
                s.text("run.required"),
            ),
            (
                u.iter().map(f).collect::<Vec<i64>>(),
                "s-control",
                s.text("run.unrequired"),
            ),
        ]
    };
    vec![
        Panel {
            id: "trace-guide".into(),
            heading: s.text("panel.trace"),
            text: vec![
                s.text("guide.trace"),
                s.text("guide.trace.measures"),
                s.text("guide.trace.game"),
            ],
            ..Panel::default()
        },
        Panel {
            id: "trace-table".into(),
            heading: s.text("panel.trace.table"),
            table: Some(table),
            wide: true,
            ..Panel::default()
        },
        Panel {
            id: "trace-guess".into(),
            heading: s.text("trace.guess"),
            figure: Some(s.chart(&series(|x| x.attribution), s.text("trace.guess"), true)),
            ..Panel::default()
        },
        Panel {
            id: "trace-anonymity".into(),
            heading: s.text("trace.anonymity"),
            figure: Some(s.chart(&series(|x| x.anonymity), s.text("trace.anonymity"), true)),
            ..Panel::default()
        },
    ]
}

fn observer(s: &Session) -> Vec<Panel> {
    let last = |v: &Vec<crate::api::Scores>| v.last().copied().unwrap_or_default();
    let avg = |v: &Vec<crate::api::Scores>, opt: bool| -> i64 {
        let tail: Vec<i64> = v
            .iter()
            .rev()
            .take(52)
            .map(|x| if opt { x.optional } else { x.score })
            .collect();
        if tail.is_empty() {
            0
        } else {
            tail.iter().sum::<i64>() / tail.len() as i64
        }
    };
    let (m, u) = (last(&s.obs_main), last(&s.obs_unrequired));
    let score = |v: i64| pct(v);
    let mut actions: Vec<Action> = s
        .opened
        .iter()
        .map(|&c| Action {
            label: fill(&s.text("action.ledger.closeone"), &[("circle", s.circle_name(c))]),
            ..s.action("ledger.close", c, "action.ledger.close")
        })
        .collect();
    if s.opened.len() < MAX_OPENED {
        actions.push(s.action(
            "look",
            format!("circle:{}", s.params.founders),
            "action.observer.pick",
        ));
    }
    let opened = if s.opened.is_empty() {
        s.text("none")
    } else {
        s.opened
            .iter()
            .map(|&c| s.circle_name(c))
            .collect::<Vec<_>>()
            .join(", ")
    };
    let table = Table {
        cols: [
            "col.run",
            "col.thisweek",
            "col.year",
            "col.optthisweek",
            "col.optyear",
        ]
        .iter()
        .map(|k| s.text(k))
        .collect(),
        rows: vec![
            Row {
                cells: vec![
                    s.text("run.required"),
                    score(m.score),
                    score(avg(&s.obs_main, false)),
                    score(m.optional),
                    score(avg(&s.obs_main, true)),
                ],
                act: None,
                cls: String::new(),
            },
            Row {
                cells: vec![
                    s.text("run.unrequired"),
                    score(u.score),
                    score(avg(&s.obs_unrequired, false)),
                    score(u.optional),
                    score(avg(&s.obs_unrequired, true)),
                ],
                act: None,
                cls: String::new(),
            },
        ],
        pager: Vec::new(),
        note: if s.params.delegation() {
            format!("{} {}", s.text("note.observer"), s.text("note.observer.offlink"))
        } else {
            s.text("note.observer")
        },
    };
    let mut worst = s.reading.placed.clone();
    worst.sort_by(|a, b| {
        (b.estimate - b.truth)
            .abs()
            .cmp(&(a.estimate - a.truth).abs())
            .then(a.buyer.cmp(&b.buyer))
    });
    let misplaced = Table {
        cols: [
            "col.buyer",
            "col.seller",
            "col.estimate",
            "col.truth",
            "col.error",
        ]
        .iter()
        .map(|k| s.text(k))
        .collect(),
        rows: worst
            .iter()
            .take(s.conf.rows as usize / 2)
            .map(|p| Row {
                cells: vec![
                    s.circle_name(p.buyer),
                    s.circle_name(p.seller),
                    money(p.estimate),
                    money(p.truth),
                    money((p.estimate - p.truth).abs()),
                ],
                act: act("look", format!("circle:{}", p.buyer)),
                cls: String::new(),
            })
            .collect(),
        pager: Vec::new(),
        note: String::new(),
    };
    let series = |v: &Vec<crate::api::Scores>| v.iter().map(|x| x.optional).collect::<Vec<i64>>();
    vec![
        Panel {
            id: "observer-guide".into(),
            heading: s.text("panel.observer"),
            text: vec![
                s.text("guide.observer"),
                s.text("guide.observer.score"),
                s.text("guide.observer.game"),
            ],
            kv: vec![s.kv("kv.opened", opened)],
            actions,
            ..Panel::default()
        },
        Panel {
            id: "observer-scores".into(),
            wide: true,
            heading: s.text("panel.observer.scores"),
            table: Some(table),
            ..Panel::default()
        },
        Panel {
            id: "observer-chart".into(),
            wide: true,
            heading: s.text("panel.observer.chart"),
            figure: Some(s.chart(
                &[
                    (series(&s.obs_main), "s-main", s.text("run.required")),
                    (series(&s.obs_unrequired), "s-control", s.text("run.unrequired")),
                ],
                s.text("panel.observer.chart"),
                true,
            )),
            ..Panel::default()
        },
        Panel {
            id: "observer-worst".into(),
            wide: true,
            heading: s.text("panel.observer.worst"),
            table: Some(misplaced),
            ..Panel::default()
        },
    ]
}

// ---------------------------------------------------------------- results

/// The measures of one run at its current week, for the results table.
pub struct Facts {
    pub gini: i64,
    pub top1: i64,
    pub top10: i64,
    pub poorer: i64,
    pub required_share: i64,
    pub violated: i64,
    pub kurtosis: i64,
    pub autocorrelation: i64,
}

pub fn facts(w: &World) -> Facts {
    let n = w.layout().circles() as usize;
    let cw: Vec<i64> = (0..n as u32).map(|c| w.wealth_of(c)).collect();
    let weeks = w.wealth.len();
    let poorer = if weeks > 52 {
        let then = &w.wealth[weeks - 53];
        cw.iter()
            .enumerate()
            .filter(|(i, &v)| v < then[*i] as i64)
            .count() as i64
            * 1000
            / n as i64
    } else {
        0
    };
    let tail = &w.totals[w.totals.len().saturating_sub(52)..];
    let req: i64 = tail.iter().map(|t| t.required_money).sum();
    let opt: i64 = tail.iter().map(|t| t.optional_money).sum();
    let commits: i64 = tail
        .iter()
        .map(|t| (t.discharged + t.short + t.violated) as i64)
        .sum();
    let violated: i64 = tail.iter().map(|t| t.violated as i64).sum();
    let from = weeks.saturating_sub(53);
    let mut pooled = Vec::new();
    let mut series = Vec::new();
    for c in 0..n {
        let s: Vec<i64> = (from + 1..weeks)
            .map(|wk| stats::change(w.prices[wk - 1][c] as i64, w.prices[wk][c] as i64))
            .collect();
        pooled.extend(s.iter().copied());
        series.push(s);
    }
    Facts {
        gini: stats::gini(&cw),
        top1: stats::top_share(&cw, (n / 100).max(1)),
        top10: stats::top_share(&cw, (n / 10).max(1)),
        poorer,
        required_share: if req + opt > 0 {
            req * 1000 / (req + opt)
        } else {
            0
        },
        violated: if commits > 0 { violated * 1000 / commits } else { 0 },
        kurtosis: stats::excess_kurtosis(&pooled),
        autocorrelation: stats::autocorrelation(&series),
    }
}

fn results(s: &Session) -> Vec<Panel> {
    let (a, b, c) = (facts(&s.main), facts(&s.control), facts(&s.unrequired));
    let zi = stats::zero_intelligence(s.layout(), s.seed, s.main.week, true);
    let zn = zi.len();
    let zg = stats::gini(&zi);
    let dash = || "-".to_string();
    let row = |key: &str, f: &dyn Fn(&Facts) -> String, z: String| Row {
        cells: vec![s.text(key), f(&a), f(&b), f(&c), z, s.text(&format!("{key}.ref"))],
        act: None,
        cls: String::new(),
    };
    let rows = vec![
        row("fact.gini", &|f| decimal(f.gini), decimal(zg)),
        row(
            "fact.top1",
            &|f| pct(f.top1),
            pct(stats::top_share(&zi, (zn / 100).max(1))),
        ),
        row(
            "fact.top10",
            &|f| pct(f.top10),
            pct(stats::top_share(&zi, (zn / 10).max(1))),
        ),
        row("fact.poorer", &|f| pct(f.poorer), dash()),
        row("fact.required", &|f| pct(f.required_share), dash()),
        row("fact.violated", &|f| pct(f.violated), dash()),
        row("fact.kurtosis", &|f| decimal(f.kurtosis), dash()),
        row("fact.autocorrelation", &|f| decimal(f.autocorrelation), dash()),
    ];
    let p = &s.params;
    let w = s.w();
    let max_cash = w.cash.iter().copied().max().unwrap_or(0);
    let max_savings = w.savings.iter().copied().max().unwrap_or(0);
    let max_stock = (0..s.layout().circles())
        .map(|c| w.stock_of(c))
        .max()
        .unwrap_or(0);
    let quarter = &w.totals[w.totals.len().saturating_sub(13)..];
    let changed: u32 = quarter.iter().map(|t| t.prices_changed).sum();
    let of = |a: i64, b: i64| fill(&s.text("health.of"), &[("a", money(a)), ("b", money(b))]);
    let all_hold = s.main.ledger_holds() && s.control.ledger_holds() && s.unrequired.ledger_holds();
    vec![
        Panel {
            id: "results-guide".into(),
            heading: s.text("panel.results"),
            text: vec![s.text("guide.results")],
            ..Panel::default()
        },
        Panel {
            id: "facts".into(),
            wide: true,
            heading: s.text("panel.facts"),
            table: Some(Table {
                cols: [
                    "col.measure",
                    "col.thisrun",
                    "col.control",
                    "col.unrequired",
                    "col.zi",
                    "col.review",
                ]
                .iter()
                .map(|k| s.text(k))
                .collect(),
                rows,
                pager: Vec::new(),
                note: s.text("note.facts"),
            }),
            ..Panel::default()
        },
        Panel {
            id: "health".into(),
            heading: s.text("panel.health"),
            kv: vec![
                s.kv("health.ledger", s.text(if all_hold { "yes" } else { "no" })),
                s.kv("health.cash", of(max_cash, p.cash_bound())),
                s.kv("health.savings", of(max_savings, p.savings_bound())),
                s.kv("health.stock", of(max_stock, p.stock_bound())),
                s.kv(
                    "health.prices",
                    fill(
                        &s.text("health.prices.value"),
                        &[("n", money(changed as i64)), ("weeks", quarter.len().to_string())],
                    ),
                ),
                s.kv(
                    "health.trade",
                    money(w.totals.last().map(|t| t.outside_units).unwrap_or(0)),
                ),
            ],
            ..Panel::default()
        },
    ]
}

// ------------------------------------------------------------------ about

fn about(s: &Session) -> Vec<Panel> {
    let sizes = |name: &str, current: u32| -> Vec<Action> {
        [4u32, 6, 8, 10, 12]
            .iter()
            .map(|&n| Action {
                current: n == current,
                label: n.to_string(),
                ..s.action(name, n, "title")
            })
            .collect()
    };
    let mut size_actions = sizes("size.people", s.params.layout.people);
    size_actions.extend(sizes("size.cubes", s.params.layout.cubes));
    vec![
        Panel {
            id: "intro".into(),
            heading: s.text("panel.about"),
            text: vec![
                s.text("intro"),
                s.text("about.how"),
                s.text("about.credit"),
                s.text("about.share"),
                s.text("about.shares"),
            ],
            ..Panel::default()
        },
        Panel {
            id: "rules".into(),
            heading: s.text("panel.rules"),
            text: (1..=9)
                .map(|i| match (i, s.params.delegation()) {
                    (4, true) => s.text("rule.4.delegation"),
                    _ => s.text(&format!("rule.{i}")),
                })
                .collect(),
            ..Panel::default()
        },
        Panel {
            id: "size".into(),
            heading: s.text("panel.size"),
            text: vec![fill(
                &s.text("about.size"),
                &[
                    ("people", s.params.layout.people.to_string()),
                    ("cubes", s.params.layout.cubes.to_string()),
                    ("circles", money(s.layout().circles() as i64)),
                    ("persons", money(s.layout().persons() as i64)),
                ],
            )],
            actions: size_actions,
            ..Panel::default()
        },
        Panel {
            id: "ruleset".into(),
            heading: s.text("panel.ruleset"),
            text: vec![fill(
                &s.text("about.ruleset"),
                &[("lean_budget", money(crate::econ::LEAN_BUDGET))],
            )],
            actions: [("published", false), ("delegation", true)]
                .iter()
                .map(|&(v, on)| Action {
                    current: s.params.delegation() == on,
                    ..s.action("rules", v, &format!("rules.{v}"))
                })
                .collect(),
            ..Panel::default()
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_written_by_hand_rules() {
        assert_eq!(money(1234567), "1,234,567");
        assert_eq!(money(-950), "-950");
        assert_eq!(money(0), "0");
        assert_eq!(pct(125), "12.5%");
        assert_eq!(pct(-5), "-0.5%");
        assert_eq!(decimal(512), "0.51");
        assert_eq!(decimal(-1250), "-1.25");
        assert_eq!(pct_fine(1953), "0.19%");
        assert_eq!(ratio(5000, 2000), "2.50×");
    }

    #[test]
    fn shares_are_written_to_three_figures() {
        // 123,456 millionths is 12.3456%: three figures, 12.3%
        assert_eq!(share_text(123_456), "12.3%");
        // 19,530 is 1.953%: 1.95%
        assert_eq!(share_text(19_530), "1.95%");
        // 1,955 is 0.1955%: rounded half up to 0.196%
        assert_eq!(share_text(1_955), "0.196%");
        // 47 is 0.0047%, the finest a millionth allows
        assert_eq!(share_text(47), "0.0047%");
        assert_eq!(share_text(1_000_000), "100.0%");
        // one circle of 512 with equal money: 1,000,000 / 512 = 1,953
        assert_eq!(millionths(8_000, 4_096_000), 1_953);
        assert_eq!(millionths(5, 0), 0);
    }

    #[test]
    fn sine_and_cosine_at_the_quarters() {
        assert_eq!(
            (sin_deg(0), sin_deg(90), sin_deg(180), sin_deg(270)),
            (0, 10_000, 0, -10_000)
        );
        assert_eq!(cos_deg(0), 10_000);
        assert_eq!(sin_deg(-30), -5000);
        // the first of four points is at the top, the second to the right
        assert_eq!(polar(100, 100, 50, 0, 4), (100, 50));
        assert_eq!(polar(100, 100, 50, 1, 4), (150, 100));
    }

    #[test]
    fn the_drawn_cube_puts_top_corners_above_and_no_two_corners_together() {
        // corner 0 (0,0,0) and corner 4 (0,0,1) share x and differ by s in y
        let (x0, y0) = iso(500, 300, 100, 0);
        let (x4, y4) = iso(500, 300, 100, 4);
        assert_eq!(x0, x4);
        assert_eq!(y0 - y4, 100);
        // corner 0 is at (500 - 50 - 22, 300 + 50 + 15) = (428, 365)
        assert_eq!((x0, y0), (428, 365));
        let mut points: Vec<(i64, i64)> = (0..8).map(|c| iso(500, 300, 100, c)).collect();
        points.sort();
        points.dedup();
        assert_eq!(points.len(), 8);
    }

    #[test]
    fn tiers_split_places_into_fifths_richest_first() {
        let t = tiers_of(&[10, 50, 40, 30, 20, 60, 70, 80, 90, 100]);
        // 100 and 90 are the top fifth; 10 and 20 the bottom
        assert_eq!(t, vec![5, 3, 4, 4, 5, 3, 2, 2, 1, 1]);
    }
}
