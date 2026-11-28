//! The page's data files: the reader-visible strings (`data/strings.json`)
//! and the presentation numbers (`data/ui.json`). The core decides whether
//! they are usable before the page draws anything.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Every reader-visible string, by key. A value may hold `{placeholders}`
/// the core fills.
pub type Strings = BTreeMap<String, String>;

/// Why a data file cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StringsError {
    NotJson(String),
    Empty(String),
}

impl StringsError {
    /// The message the page shows. Wording that depends on the rule stays
    /// beside the rule.
    pub fn message(&self) -> String {
        match self {
            StringsError::NotJson(detail) => {
                format!("The strings file could not be read: {detail}")
            }
            StringsError::Empty(field) => format!("The strings file has an empty \"{field}\"."),
        }
    }
}

/// Parses and checks the strings file. `title` and `intro` must be there;
/// no value may be empty or only whitespace, because the page would draw
/// nothing.
pub fn parse_strings(json: &str) -> Result<Strings, StringsError> {
    let strings: Strings = serde_json::from_str(json).map_err(|e| StringsError::NotJson(e.to_string()))?;
    let title = strings.get("title").map(|s| s.as_str()).unwrap_or("");
    if title.trim().is_empty() {
        return Err(StringsError::Empty("title".into()));
    }
    for (k, v) in &strings {
        if v.trim().is_empty() {
            return Err(StringsError::Empty(k.clone()));
        }
    }
    if !strings.contains_key("intro") {
        return Err(StringsError::Empty("intro".into()));
    }
    Ok(strings)
}

/// Fills `{name}` placeholders. A placeholder with no value is left as it
/// is, so a test can find it.
pub fn fill(template: &str, values: &[(&str, String)]) -> String {
    let mut out = template.to_string();
    for (k, v) in values {
        out = out.replace(&format!("{{{k}}}"), v);
    }
    out
}

/// Presentation numbers: sizes on the map and the charts, rows a page,
/// and the play speeds. Kept in `data/ui.json` (CLAUDE.md rule 4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UiConf {
    pub map_w: i64,
    pub map_h: i64,
    pub world_scale: i64,
    pub world_ring_r: i64,
    pub world_dot_r: i64,
    pub ring_r: i64,
    pub ring_cube_scale: i64,
    pub ring_dot_r: i64,
    pub cube_scale: i64,
    pub cube_node_r: i64,
    pub circle_r: i64,
    pub circle_node_r: i64,
    pub circle_hub_r: i64,
    pub label_gap: i64,
    pub stub: i64,
    pub chart_w: i64,
    pub chart_h: i64,
    pub chart_pad: i64,
    pub chart_points: i64,
    pub rows: i64,
    /// [weeks a second as shown, milliseconds a tick, weeks a tick]
    pub speeds: Vec<[i64; 3]>,
    pub start_speed: i64,
    pub max_weeks: i64,
}

pub fn parse_conf(json: &str) -> Result<UiConf, String> {
    let conf: UiConf =
        serde_json::from_str(json).map_err(|e| format!("The layout file could not be read: {e}"))?;
    if conf.speeds.is_empty() || conf.rows < 1 || conf.chart_points < 2 {
        return Err("The layout file needs at least one speed, one row and two chart points.".into());
    }
    Ok(conf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_complete_file_is_accepted() {
        let s = parse_strings(r#"{"title": "T", "intro": "I"}"#).unwrap();
        assert_eq!(s["title"], "T");
        assert_eq!(s["intro"], "I");
    }

    #[test]
    fn an_empty_title_is_rejected_by_name() {
        let e = parse_strings(r#"{"title": "  ", "intro": "I"}"#).unwrap_err();
        assert_eq!(e, StringsError::Empty("title".into()));
        assert_eq!(e.message(), "The strings file has an empty \"title\".");
    }

    #[test]
    fn an_empty_value_is_rejected_by_name() {
        let e = parse_strings(r#"{"title": "T", "intro": "I", "tab.look": ""}"#).unwrap_err();
        assert_eq!(e, StringsError::Empty("tab.look".into()));
    }

    #[test]
    fn a_missing_title_is_rejected_by_name() {
        let e = parse_strings(r#"{"intro": "I"}"#).unwrap_err();
        assert_eq!(e, StringsError::Empty("title".into()));
    }

    #[test]
    fn a_missing_intro_is_rejected() {
        assert!(parse_strings(r#"{"title": "T"}"#).is_err());
    }

    #[test]
    fn text_that_is_not_json_is_rejected() {
        assert!(matches!(parse_strings("title: T"), Err(StringsError::NotJson(_))));
    }

    #[test]
    fn placeholders_are_filled_and_unknown_ones_kept() {
        assert_eq!(fill("Week {n} of {m}", &[("n", "3".into())]), "Week 3 of {m}");
    }
}
