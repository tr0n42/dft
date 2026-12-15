//! Live tuning (8 Dec, Benjamin: iterate faster). Numbers worth trying out
//! on screen are named in data/tune.toml, each with its range and a note;
//! the game reads the file again whenever it is saved, and its F1 panel has
//! a slider for each. The code asks for a number by name with the value it
//! has always had (`Tune::get`), so with no file, or the name not in it,
//! nothing changes, and tests run as they always have.
//!
//! Numbers marked `sim` live in the simulation (`World::tune`), given to it
//! through `Sim::apply` so a recording keeps every change (see replay.rs);
//! the rest are the screen's own.
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::Path;

/// The simulation's tuned numbers, by name; and the spectacle lever's
/// factors and positions for every part, worked out once after a change
/// (asked for by name, a formatted key and four lookups a time, per crater
/// cell: the code review of 14 Dec 2026).
#[derive(Clone, Debug, Default)]
pub struct Tune(BTreeMap<String, f64>, std::sync::OnceLock<(Vec<f64>, Vec<f64>)>);

impl Tune {
    /// The number named `key`, or `default` (the value the code had before
    /// it could be tuned) if it isn't set.
    #[inline]
    pub fn get(&self, key: &str, default: f64) -> f64 {
        if self.0.is_empty() {
            return default;
        }
        self.0.get(key).copied().unwrap_or(default)
    }

    pub fn set(&mut self, key: &str, value: f64) {
        self.0.insert(key.to_string(), value);
        self.1 = std::sync::OnceLock::new();
    }

    fn lever(&self) -> &(Vec<f64>, Vec<f64>) {
        self.1.get_or_init(|| crate::spectacle::all(|k, d| self.get(k, d)))
    }

    /// Times today's value for `part` by the spectacle lever (as
    /// `spectacle::factor` over these numbers).
    pub fn spectacle(&self, part: crate::spectacle::Part) -> f64 {
        self.lever().0[part as usize]
    }

    /// Where the lever is for `part` (as `spectacle::position`).
    pub fn spectacle_position(&self, part: crate::spectacle::Part) -> f64 {
        self.lever().1[part as usize]
    }
}

/// One number in data/tune.toml.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub key: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    /// Whether the simulation uses it (else only the screen).
    pub sim: bool,
    pub note: String,
}

#[derive(Deserialize)]
struct RawEntry {
    value: f64,
    min: f64,
    max: f64,
    #[serde(default)]
    sim: bool,
    #[serde(default)]
    note: String,
}

/// The numbers in a tuning file, in the file's order of names (A to Z).
pub fn load(path: &Path) -> Result<Vec<Entry>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    parse(&text)
}

pub fn parse(text: &str) -> Result<Vec<Entry>, String> {
    let raw: BTreeMap<String, RawEntry> = toml::from_str(text).map_err(|e| e.to_string())?;
    Ok(raw.into_iter().map(|(key, r)| Entry { key, value: r.value, min: r.min, max: r.max, sim: r.sim, note: r.note }).collect())
}

/// The file's text for `entries` (as `parse` reads it), with its heading.
pub fn write(entries: &[Entry]) -> String {
    let mut o = String::from(HEADING);
    for e in entries {
        o += &format!("\n[{}]\nvalue = {:?}\nmin = {:?}\nmax = {:?}\n", e.key, e.value, e.min, e.max);
        if e.sim {
            o += "sim = true\n";
        }
        if !e.note.is_empty() {
            o += &format!("note = {:?}\n", e.note);
        }
    }
    o
}

const HEADING: &str = "# Live tuning: numbers to try out while the game runs (src/tune.rs).
# Change a value and save: the running game picks it up within a second.
# Or use the sliders under F1 > tuning, and \"save\" there to keep them.
# `sim = true`: the simulation's (kept in recordings); else the screen's.
# Delete an entry to go back to the value in the code.
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tuning_file_reads_back_as_written() {
        let e = vec![
            Entry { key: "a_number".into(), value: 0.2, min: 0.0, max: 1.0, sim: true, note: "a \"quoted\" note".into() },
            Entry { key: "b_number".into(), value: 24.0, min: 1.0, max: 60.0, sim: false, note: String::new() },
        ];
        assert_eq!(parse(&write(&e)).unwrap(), e);
        let mut t = Tune::default();
        assert_eq!(t.get("x", 3.0), 3.0);
        t.set("x", 4.0);
        assert_eq!(t.get("x", 3.0), 4.0);
    }
}
