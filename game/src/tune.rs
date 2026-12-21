//! Live tuning (see the sim's src/tune.rs): data/tune.toml read at the start
//! and again within half a second of being saved, and a slider for each of
//! its numbers in the F1 panel. The simulation's numbers (`sim = true`) are
//! handed to its thread (`Shared::tune`), which gives them to it as inputs,
//! so recordings keep them; the screen's own are read with `screen`.
use crate::Run;
use bevy::prelude::*;
use bevy_egui::egui;
use dft_sim::tune::Entry;
use std::collections::BTreeMap;
use std::sync::RwLock;
use std::time::SystemTime;

pub struct TunePlugin;

impl Plugin for TunePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Tuning::default()).add_systems(Update, watch_file);
    }
}

#[derive(Resource, Default)]
pub struct Tuning {
    pub entries: Vec<Entry>,
    /// When the file was last read (its time as saved), None before.
    read: Option<SystemTime>,
    since: f64,
    /// Why the file last failed to read, if it did.
    pub error: Option<String>,
    /// The sliders moved since it was last saved.
    pub changed: bool,
    /// What the panel's search box holds: only sliders whose name has it are shown.
    pub filter: String,
}

/// The screen's tuned numbers, by name.
static SCREEN: RwLock<BTreeMap<String, f64>> = RwLock::new(BTreeMap::new());

/// The screen's number named `key`, or `default` (its value in the code) if
/// data/tune.toml doesn't set it.
pub fn screen(key: &str, default: f64) -> f64 {
    if let Some(v) = ab(key) {
        return v;
    }
    if let Some(v) = forced().get(key) {
        return *v;
    }
    SCREEN.read().ok().and_then(|m| m.get(key).copied()).unwrap_or(default)
}

/// The A/B phase (`DFT_SMOKEAB=key=a|b`, a measuring aid): which of two values `key` takes,
/// flipped by the smoke's timing (smoke/gpu.rs) each time it prints, so two setups are timed in
/// turn in one run, under the same clock speeds on the card (runs apart differed by a quarter).
pub static AB_PHASE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

fn ab(key: &str) -> Option<f64> {
    static AB: std::sync::OnceLock<Option<(String, f64, f64)>> = std::sync::OnceLock::new();
    let ab = AB.get_or_init(|| {
        let v = std::env::var("DFT_SMOKEAB").ok()?;
        let (k, vals) = v.split_once('=')?;
        let (a, b) = vals.split_once('|')?;
        Some((k.trim().to_string(), a.trim().parse().ok()?, b.trim().parse().ok()?))
    });
    let (k, a, b) = ab.as_ref()?;
    // (Three prints a phase: the first, while the change settles, left out by the reader.)
    (k == key).then(|| if (AB_PHASE.load(std::sync::atomic::Ordering::Relaxed) / 3) % 2 == 0 { *a } else { *b })
}

/// Numbers set at launch, over data/tune.toml and its sliders:
/// `DFT_TUNE=smoke_life_s=60,spectacle=1` (a .bat's trial switch).
fn forced() -> &'static BTreeMap<String, f64> {
    static F: std::sync::OnceLock<BTreeMap<String, f64>> = std::sync::OnceLock::new();
    F.get_or_init(|| {
        std::env::var("DFT_TUNE")
            .unwrap_or_default()
            .split(',')
            .filter_map(|kv| {
                let (k, v) = kv.split_once('=')?;
                Some((k.trim().to_string(), v.trim().parse().ok()?))
            })
            .collect()
    })
}

/// Bumped whenever the screen's numbers change (see `lever`).
static SCREEN_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// The spectacle lever's factors and positions for every part, worked out
/// again only when the screen's numbers have changed: asked for by name, a
/// formatted key and four lookups a time, it was asked per hauler and
/// several times per blast every frame (the code review of 14 Dec 2026).
fn lever(part: dft_sim::spectacle::Part) -> (f64, f64) {
    static CACHE: RwLock<(u64, Vec<f64>, Vec<f64>)> = RwLock::new((0, Vec::new(), Vec::new()));
    let generation = SCREEN_GEN.load(std::sync::atomic::Ordering::Acquire);
    if let Ok(c) = CACHE.read() {
        if c.0 == generation {
            return (c.1[part as usize], c.2[part as usize]);
        }
    }
    let (f, p) = dft_sim::spectacle::all(screen);
    let out = (f[part as usize], p[part as usize]);
    if let Ok(mut c) = CACHE.write() {
        *c = (generation, f, p);
    }
    out
}

/// Times today's value for a part of a blast, by the spectacle lever
/// (dft_sim::spectacle) as data/tune.toml sets it.
pub fn spectacle(part: dft_sim::spectacle::Part) -> f64 {
    lever(part).0
}

/// Where the spectacle lever is for `part` (0 to 1).
pub fn spectacle_position(part: dft_sim::spectacle::Part) -> f64 {
    lever(part).1
}

/// For what a real blast doesn't show at all: 0 at the lever's real end
/// (for `part`), 1 at today's look, 2 at the movie end, evenly between.
pub fn unreal(part: dft_sim::spectacle::Part) -> f64 {
    let s = lever(part).1;
    let t = dft_sim::spectacle::TODAY;
    if s <= t { s / t } else { 1.0 + (s - t) / (1.0 - t) }
}

fn path() -> std::path::PathBuf {
    crate::data_dir().join("tune.toml")
}

impl Tuning {
    /// Hand `e`'s value on: to the simulation or the screen.
    fn give(run: &Run, e: &Entry) {
        // (The simulation's numbers are the screen's to read too: the
        // spectacle lever is both.)
        if e.sim {
            run.0.tune.lock().push((e.key.clone(), e.value));
        }
        if let Ok(mut m) = SCREEN.write() {
            m.insert(e.key.clone(), e.value);
            SCREEN_GEN.fetch_add(1, std::sync::atomic::Ordering::Release);
        }
    }

    /// The F1 panel's section: a slider for each number, and saving them.
    pub fn sliders(&mut self, ui: &mut egui::Ui, run: &Run) {
        if let Some(e) = &self.error {
            ui.colored_label(egui::Color32::LIGHT_RED, format!("data/tune.toml: {e}"));
        }
        if self.entries.is_empty() {
            ui.monospace("nothing to tune (data/tune.toml)");
        }
        // (A search box: 81 sliders in one list, and Benjamin could not find smoke_night, 21 Dec.)
        ui.horizontal(|ui| {
            ui.label("find");
            ui.text_edit_singleline(&mut self.filter);
        });
        let f = self.filter.trim().to_lowercase();
        for e in self.entries.iter_mut().filter(|e| f.is_empty() || e.key.to_lowercase().contains(&f)) {
            let before = e.value;
            ui.add(egui::Slider::new(&mut e.value, e.min..=e.max).text(format!("{}{}", e.key, if e.sim { "" } else { " (screen)" }))).on_hover_text(&e.note);
            if e.value != before {
                Self::give(run, e);
                self.changed = true;
            }
        }
        ui.horizontal(|ui| {
            if ui.add_enabled(self.changed, egui::Button::new("save to data/tune.toml")).clicked() {
                match std::fs::write(path(), dft_sim::tune::write(&self.entries)) {
                    Ok(()) => {
                        self.changed = false;
                        self.read = std::fs::metadata(path()).and_then(|m| m.modified()).ok();
                    }
                    Err(e) => self.error = Some(e.to_string()),
                }
            }
            if ui.add_enabled(self.changed, egui::Button::new("undo to the file")).clicked() {
                self.read = None;
            }
        });
    }
}

/// Reads data/tune.toml at the start and whenever it's saved, and hands on
/// every number that changed (all of them the first time).
fn watch_file(time: Res<Time>, run: Option<Res<Run>>, mut t: ResMut<Tuning>) {
    let Some(run) = run else { return };
    t.since += time.delta_secs_f64();
    if t.read.is_some() && t.since < 0.5 {
        return;
    }
    t.since = 0.0;
    let Ok(when) = std::fs::metadata(path()).and_then(|m| m.modified()) else { return };
    if t.read == Some(when) {
        return;
    }
    match dft_sim::tune::load(&path()) {
        Ok(new) => {
            let first = t.read.is_none() && !t.changed;
            for e in &new {
                let old = t.entries.iter().find(|o| o.key == e.key);
                if first || old.is_none_or(|o| o.value != e.value) || t.changed {
                    Tuning::give(&run, e);
                }
            }
            t.entries = new;
            t.error = None;
            t.changed = false;
        }
        Err(e) => t.error = Some(e),
    }
    t.read = Some(when);
}
