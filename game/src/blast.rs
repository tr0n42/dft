//! The test-blast panel (--blast-panel; Benjamin, 27 Nov): a yield slider
//! from 10 kt to 1 Gt (10 Mt until 29 Nov) and a Detonate button. Pressed, it picks a spot on
//! the ground within 1 km of where the view is but out of sight, counts
//! down from five, and flies the view there (zoomed to suit the yield)
//! before the charge goes off. Dragging or panning during the flight lets
//! go of the view; the charge still goes off.
use crate::Run;
use crate::view::View;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use dft_sim::charge::Charge;

pub struct BlastPlugin;

impl Plugin for BlastPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Panel>().add_systems(EguiPrimaryContextPass, panel.run_if(on)).add_systems(Update, (auto, fly).chain().run_if(on).after(crate::view::Controls));
    }
}

fn on(o: Res<crate::Options>) -> bool {
    o.blast_panel
}

/// Yield range (kt): 10 kt to 10 Gt (1 Gt until 1 Dec, when ground started
/// moving in blocks zoomed out: any force on any amount of ground).
const KT_MIN: f64 = 10.0;
const KT_MAX: f64 = 10_000_000.0;
/// The countdown (s), and how long of it the view takes to fly there.
const COUNT_S: f64 = 5.0;
const FLY_S: f64 = 3.0;

/// The countdown for a charge of `kt` (s): COUNT_S, longer past 1 Gt (about
/// 10 s at 10 Gt), as its crater is worked out during it (see
/// `Control::prime`; a 10 Gt crater takes longer than 5 s to work out).
pub fn count_s(kt: f64) -> f64 {
    COUNT_S * (kt / 1e6).max(1.0).powf(0.3)
}
/// How far from the view the spot may be (m along the ground), and the
/// least (so it is never right under the view when zoomed far out).
const REACH_M: f64 = 1000.0;
const NEAR_M: f64 = 100.0;
/// How high up a charge "in the air" goes off (m).
const AIR_M: f64 = 150.0;
/// How deep a sapper buries a charge, per cube root of its kt (m; as in
/// data/economy.toml), for framing the view.
const SAPPER_M_PER_CBRT_KT: f64 = 36.8;

#[derive(Clone, Copy, PartialEq)]
enum Depth {
    Buried,
    Ground,
    Air,
}

#[derive(Resource)]
struct Panel {
    kt: f64,
    depth: Depth,
    charge: Charge,
    count: Option<Count>,
    /// Why no spot could be picked, if one couldn't.
    note: Option<String>,
}

impl Default for Panel {
    fn default() -> Panel {
        Panel { kt: 10.0, depth: Depth::Buried, charge: Charge::Nuclear, count: None, note: None }
    }
}

/// A countdown under way.
#[derive(Clone, Copy)]
struct Count {
    began: f64,
    blast: crate::sim::TestBlast,
    /// The view when it began and where it is flown to (x, y, m per pixel).
    from: (f64, f64, f64),
    to: (f64, f64, f64),
    /// How far out the view swings midway (natural log of the factor).
    swing: f64,
    /// The view as last set, to see whether the player has moved it since;
    /// None once the player has (or the flight is over).
    flying: Option<(f64, f64, f64)>,
}

/// A kind's name with a capital, for the list.
fn title(c: Charge) -> String {
    let n = c.name();
    n[..1].to_ascii_uppercase() + &n[1..]
}

fn label(kt: f64) -> String {
    if kt >= 1_000_000.0 {
        format!("{:.2} Gt", kt / 1_000_000.0)
    } else if kt >= 1000.0 {
        format!("{:.1} Mt", kt / 1000.0)
    } else {
        format!("{kt:.0} kt")
    }
}

#[allow(clippy::too_many_arguments)]
fn panel(mut contexts: EguiContexts, run: Option<Res<Run>>, mut p: ResMut<Panel>, view: Res<View>, body: Res<crate::Body>, time: Res<Time<Real>>) -> Result {
    let Some(run) = run else { return Ok(()) };
    let ctx = contexts.ctx_mut()?;
    let now = time.elapsed_secs_f64();
    let counting = p.count.is_some();
    egui::Window::new("Test blast")
        .id(egui::Id::new("blast-window"))
        .collapsible(true)
        .resizable(false)
        .anchor(egui::Align2::RIGHT_BOTTOM, [-10.0, -10.0])
        .show(ctx, |ui| {
            ui.add_enabled_ui(!counting, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Yield");
                    let s = egui::Slider::new(&mut p.kt, KT_MIN..=KT_MAX).logarithmic(true).custom_formatter(|v, _| label(v)).custom_parser(|t| {
                        let t = t.trim().to_ascii_lowercase();
                        let (n, k) = if let Some(n) = t.strip_suffix("gt") {
                            (n, 1_000_000.0)
                        } else if let Some(n) = t.strip_suffix("mt") {
                            (n, 1000.0)
                        } else {
                            (t.strip_suffix("kt").unwrap_or(&t), 1.0)
                        };
                        n.trim().parse::<f64>().ok().map(|v| v * k)
                    });
                    ui.add(s);
                });
                // (A fissure charge's dart always goes in from the ground.)
                let dart = p.charge == Charge::Fissure;
                ui.add_enabled_ui(!dart, |ui| {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut p.depth, Depth::Buried, "Buried").on_hover_text("As deep as a sapper buries it");
                        ui.radio_value(&mut p.depth, Depth::Ground, "On the ground");
                        ui.radio_value(&mut p.depth, Depth::Air, "In the air").on_hover_text("150 m up");
                    })
                })
                .response
                .on_disabled_hover_text("Its dart drives itself in from the ground");
                ui.horizontal(|ui| {
                    ui.label("Kind");
                    egui::ComboBox::from_id_salt("blast-kind").selected_text(title(p.charge)).width(150.0).show_ui(ui, |ui| {
                        for c in Charge::ALL {
                            // (Kinds not built yet are listed, greyed out.)
                            let text = if c.built() { title(c) } else { format!("{} (coming)", title(c)) };
                            ui.add_enabled_ui(c.built(), |ui| ui.selectable_value(&mut p.charge, c, text));
                        }
                    });
                });
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let b = egui::Button::new(egui::RichText::new("DETONATE").strong().color(egui::Color32::WHITE)).fill(egui::Color32::from_rgb(170, 30, 25)).min_size(egui::vec2(120.0, 30.0));
                if ui.add_enabled(!counting, b).clicked() {
                    detonate(&mut p, &run, &view, &body, now);
                }
                if let Some(c) = p.count {
                    if ui.small_button("cancel").clicked() {
                        p.count = None;
                        if let Ok(mut l) = crate::antimatter::PRELUDE.lock() {
                            *l = None;
                        }
                    }
                    ui.label(format!("{} in {:.0}", label(c.blast.kt), (count_s(c.blast.kt) - (now - c.began)).ceil().max(1.0)));
                }
            });
            if let Some(n) = &p.note {
                ui.colored_label(egui::Color32::from_rgb(240, 170, 90), n);
            }
        });
    // The countdown, big in the middle of the screen.
    let big = p.count.map(|c| format!("{:.0}", (count_s(c.blast.kt) - (now - c.began)).ceil().clamp(1.0, count_s(c.blast.kt))));
    if let Some(t) = big {
        egui::Area::new(egui::Id::new("blast-count")).anchor(egui::Align2::CENTER_TOP, [0.0, 60.0]).interactable(false).show(ctx, |ui| {
            ui.label(egui::RichText::new(t).size(96.0).strong().color(egui::Color32::from_rgb(255, 80, 60)));
        });
    }
    Ok(())
}

/// The Detonate button: pick the spot and start the countdown.
fn detonate(p: &mut Panel, run: &Run, view: &View, body: &crate::Body, now: f64) {
    p.note = None;
    let heights = run.0.out.lock().heights.as_ref().map(|h| h.1.clone());
    match pick(view, heights.as_deref().map(|v| v.as_slice()), body.0.max_radius, now) {
        Some(spot) => {
            let depth_m = match p.depth {
                Depth::Buried => None,
                Depth::Ground => Some(0.0),
                Depth::Air => Some(-AIR_M),
            };
            let blast = crate::sim::TestBlast { kt: p.kt, depth_m, charge: p.charge, at: Some(spot) };
            let count = start(blast, spot, view, now);
            p.count = Some(count);
            // Its crater worked out during the countdown (the view will be
            // at the zoom it is flown to by then).
            run.0.control.lock().prime = Some((blast, count.to.2));
            // An antimatter charge: its trap fails in the last moments.
            if blast.charge == Charge::Antimatter {
                let depth = depth_m.unwrap_or(SAPPER_M_PER_CBRT_KT * blast.kt.cbrt());
                let r = spot.0.hypot(spot.1).max(1.0);
                let at = (spot.0 / r * (r - depth), spot.1 / r * (r - depth));
                if let Ok(mut l) = crate::antimatter::PRELUDE.lock() {
                    *l = Some(crate::antimatter::Prelude { at, r: 25.0 * (blast.kt / 10.0).powf(0.25), end: now + count_s(blast.kt) });
                }
            }
        }
        None => p.note = Some("No ground near the view to put it on.".into()),
    }
}

/// With --test-blast as well (for filming): set the panel to that charge
/// and press Detonate once, 2 game seconds after --run-s.
fn auto(o: Res<crate::Options>, run: Option<Res<Run>>, mut p: ResMut<Panel>, view: Res<View>, body: Res<crate::Body>, time: Res<Time<Real>>, mut done: Local<bool>) {
    let (Some(b), Some(run)) = (o.test_blast, run) else { return };
    if *done || run.0.out.lock().stats.time < o.run_s.unwrap_or(30.0) + 2.0 {
        return;
    }
    *done = true;
    p.kt = b.kt.clamp(KT_MIN, KT_MAX);
    p.depth = match b.depth_m {
        None => Depth::Buried,
        Some(d) if d < 0.0 => Depth::Air,
        Some(_) => Depth::Ground,
    };
    p.charge = b.charge;
    detonate(&mut p, &run, &view, &body, time.elapsed_secs_f64());
}

/// The ground's distance from the centre in direction `a`, from the
/// screen's copy of the heights round the body.
fn ground(heights: Option<&[f32]>, a: f64, fallback: f64) -> f64 {
    match heights {
        Some(h) if !h.is_empty() => {
            let n = h.len();
            let i = ((a.rem_euclid(std::f64::consts::TAU) / std::f64::consts::TAU) * n as f64) as usize % n;
            h[i] as f64
        }
        _ => fallback,
    }
}

/// A spot on the ground within REACH_M (along the ground) of the point
/// under the view, out of sight if any such spot is: tried at random a few
/// dozen times; zoomed so far out that all of them are in sight, the
/// furthest one.
fn pick(view: &View, heights: Option<&[f32]>, radius: f64, now: f64) -> Option<(f64, f64)> {
    let a0 = view.y.atan2(view.x);
    let r0 = ground(heights, a0, radius);
    if r0 <= 1.0 {
        return None;
    }
    let (l, b, r, t) = view.bounds();
    let seed = (now * 1e6) as u64 ^ 0x5EED_B1A5;
    let at = |s: f64| {
        let a = a0 + s / r0;
        let g = ground(heights, a, radius);
        (a.cos() * g, a.sin() * g)
    };
    for i in 0..64 {
        let u = crate::rnd::unit(seed, i);
        let s = (NEAR_M + (REACH_M - NEAR_M) * crate::rnd::unit(seed, 100 + i)) * if u < 0.5 { -1.0 } else { 1.0 };
        let (x, y) = at(s);
        if x < l || x > r || y < b || y > t {
            return Some((x, y));
        }
    }
    let side = if crate::rnd::unit(seed, 999) < 0.5 { -1.0 } else { 1.0 };
    Some(at(side * REACH_M))
}

/// The countdown for a charge over `spot`: the view is flown to it, zoomed
/// to suit the yield (0.6 m per pixel at 10 kt, a little further out for
/// more, 2 m per pixel at 100 Mt, where everything is still worked cell by
/// cell; past that further out, where ground moves in blocks: about 6 m a
/// pixel at 1 Gt, 20 at 10 Gt),
/// the ground a quarter of the way up the screen, or for a buried charge,
/// the charge near the bottom and the ground over it.
fn start(blast: crate::sim::TestBlast, spot: (f64, f64), view: &View, now: f64) -> Count {
    // (Buried: the charge 15% of the way up, the ground over it; as deep
    // as a sapper buries it, data/economy.toml's depth_m_per_cbrt_kt.)
    // (Never past where it throws a crater: see Sim::test_blast_depth.)
    let depth = blast.depth_m.unwrap_or((SAPPER_M_PER_CBRT_KT * blast.kt.cbrt()).min(0.9 * 65.0 * blast.kt.max(1e-3).powf(0.294)));
    // (An antimatter charge in the open: out far enough to see the air it
    // lights up glowing, the ground low on the screen.)
    let tl = dft_sim::swarm::BlastTimeline::of(blast.charge, blast.kt, depth, 3_000.0, true);
    let glow = tl.glow_m;
    // (A fissure charge: out far enough to see all its fissures, and the
    // view's middle a little under the ground, so the dart coming down and
    // the fan under it both show.)
    let fissure = if blast.charge == Charge::Fissure { dft_sim::swarm::Fissures::reach_of(blast.kt) } else { 0.0 };
    let mpp = if fissure > 0.0 {
        // (Past 100 Mt further out than 2 m a pixel, as the other kinds:
        // held to 2, a 1 Gt charge's fissures didn't fit and the dart went
        // in off the top of the screen, its heave never shown; 1 Dec.)
        (2.6 * fissure / view.w.max(1.0)).max(2.2 * fissure / view.h.max(1.0)).clamp(0.3, if blast.kt > 100_000.0 { 24.0 } else { 2.0 })
    } else {
        let fine = (0.6 * (blast.kt / 10.0).cbrt()).max(2.0 * glow / view.w.max(1.0)).clamp(0.3, 2.0);
        fine.max((2.0 * (blast.kt / 100_000.0).sqrt()).min(24.0))
    };
    let r = spot.0.hypot(spot.1).max(1.0);
    let span = view.h * mpp;
    let up = if fissure > 0.0 { -0.35 * fissure } else if depth > 0.0 { (0.35 * span - depth).max(-0.25 * span) } else if glow > 0.0 { 0.4 * span } else { 0.25 * span };
    let to = (spot.0 + spot.0 / r * up, spot.1 + spot.1 / r * up, mpp);
    let from = (view.x, view.y, view.mpp);
    // Swing out midway so the way there can be seen: far enough that the
    // screen spans the distance.
    let d = (to.0 - from.0).hypot(to.1 - from.1);
    let mid = from.2.max(to.2);
    let swing = (d / (0.8 * view.w.max(1.0) * mid)).ln().max(0.0);
    Count { began: now, blast, from, to, swing, flying: Some(from) }
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Fly the view there during the countdown, and set the charge off at zero.
fn fly(mut p: ResMut<Panel>, run: Option<Res<Run>>, mut view: ResMut<View>, mut cam: ResMut<crate::camera::Camera>, mut glide: ResMut<crate::view::Glide>, time: Res<Time<Real>>) {
    let Some(run) = run else { return };
    let Some(mut c) = p.count else { return };
    let now = time.elapsed_secs_f64();
    let k = (now - c.began) / FLY_S;
    if let Some(last) = c.flying {
        // (Moved since we set it: the player has taken the view.)
        let moved = (view.x - last.0).abs() > 1e-6 || (view.y - last.1).abs() > 1e-6 || (view.mpp / last.2 - 1.0).abs() > 1e-6;
        if moved {
            c.flying = None;
        } else {
            let e = smooth(k);
            let (a, b) = (c.from, c.to);
            view.x = a.0 + (b.0 - a.0) * e;
            view.y = a.1 + (b.1 - a.1) * e;
            let ln = a.2.ln() + (b.2.ln() - a.2.ln()) * e + c.swing * (std::f64::consts::PI * e).sin();
            view.mpp = ln.exp();
            glide.to = None;
            cam.follow = None;
            cam.manual(now);
            c.flying = if k >= 1.0 { None } else { Some((view.x, view.y, view.mpp)) };
        }
    }
    if now - c.began >= count_s(c.blast.kt) {
        run.0.control.lock().blast = Some(c.blast);
        p.count = None;
    } else {
        p.count = Some(c);
    }
}
