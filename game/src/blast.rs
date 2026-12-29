//! The test-blast panel (--blast-panel; Benjamin, 27 Nov): a yield slider
//! from 10 kt to 10 Gt and a Detonate button (or B). Pressed, the charge
//! goes off at once on the ground under the middle of the screen (Benjamin,
//! 3 Dec; until then it picked a spot out of sight, counted down from five
//! and flew the view there). A kinetic strike is called in to arrive a
//! moment later (KINETIC_LEAD_S), to be seen coming in; a salvo arrives
//! over its stagger.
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
const KT_MIN: f64 = 0.1;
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
/// How long a kinetic strike or ion beam fired from the panel takes to
/// arrive (s): long enough for the spotter drone to fly down and paint the
/// spot for a couple of seconds first (units.rs `spotters`; until 10 Dec
/// 1.5 s, and the spotter was already lasing when the button was pressed;
/// 5 s so it can look the ground over first: the critics).
const KINETIC_LEAD_S: f64 = crate::units::SPOT_LEAD_S;
/// How high up a charge "in the air" goes off (m).
const AIR_M: f64 = 150.0;

#[derive(Clone, Copy, PartialEq)]
enum Depth {
    Buried,
    Ground,
    Air,
}

/// A kinetic strike's projectile's materials (name, kg/m3).
const MATERIALS: [(&str, f64); 4] = [("Tungsten", 19_300.0), ("Iron", 7_800.0), ("Rock", 3_000.0), ("Ice", 900.0)];

#[derive(Resource)]
struct Panel {
    kt: f64,
    depth: Depth,
    charge: Charge,
    /// A kinetic strike's projectile (set on the panel: mass, speed, shape,
    /// material, angle, heading; its yield follows).
    imp: dft_sim::swarm::Impactor,
    /// An ion cannon's beam (set on the panel).
    beam: dft_sim::swarm::IonBeam,
    /// Sent as a salvo (a MIRV), and how.
    mirv: bool,
    salvo: dft_sim::swarm::Salvo,
    count: Option<Count>,
    /// Why no spot could be picked, if one couldn't.
    note: Option<String>,
}

impl Default for Panel {
    fn default() -> Panel {
        Panel { kt: 10.0, depth: Depth::Buried, charge: Charge::Nuclear, imp: crate::sim::default_impactor(1.0), beam: dft_sim::swarm::IonBeam::default(), mirv: false, salvo: dft_sim::swarm::Salvo { count: 6, spread_m: 1500.0, pattern: dft_sim::swarm::Pattern::Scatter, height_min_m: 0.0, height_max_m: 0.0, stagger_s: 2.0, waves: 1, interval_s: 3.0 }, count: None, note: None }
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
    } else if kt >= 1.0 {
        format!("{kt:.0} kt")
    } else {
        format!("{:.0} t", kt * 1000.0)
    }
}

#[allow(clippy::too_many_arguments)]
fn panel(mut contexts: EguiContexts, run: Option<Res<Run>>, mut p: ResMut<Panel>, view: Res<View>, body: Res<crate::Body>, time: Res<Time<Real>>) -> Result {
    // (Not over the campaign's screens: campaign.rs.)
    if crate::campaign::covering() {
        return Ok(());
    }
    let Some(run) = run else { return Ok(()) };
    // (A debug panel: only with the debug panels open, dev.rs.)
    if !crate::dev::debug() {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?;
    let now = time.elapsed_secs_f64();
    let counting = p.count.is_some();
    egui::Window::new("Test blast")
        .id(egui::Id::new("blast-window"))
        .collapsible(true)
        .resizable(false)
        .anchor(egui::Align2::RIGHT_TOP, [-crate::dev::MARGIN, crate::hud::below(ctx) + 40.0])
        .show(ctx, |ui| {
            ui.add_enabled_ui(!counting, |ui| {
                let kinetic = p.charge == Charge::Kinetic || p.charge == Charge::Ion;
                ui.add_enabled_ui(!kinetic, |ui| {
                ui.horizontal(|ui| {
                    ui.label("Yield");
                    let s = egui::Slider::new(&mut p.kt, KT_MIN..=KT_MAX).logarithmic(true).custom_formatter(|v, _| label(v)).custom_parser(|t| {
                        let t = t.trim().to_ascii_lowercase();
                        let (n, k) = if let Some(n) = t.strip_suffix("gt") {
                            (n, 1_000_000.0)
                        } else if let Some(n) = t.strip_suffix("mt") {
                            (n, 1000.0)
                        } else if let Some(n) = t.strip_suffix("kt") {
                            (n, 1.0)
                        } else if let Some(n) = t.strip_suffix('t') {
                            (n, 0.001)
                        } else {
                            (t.as_str(), 1.0)
                        };
                        n.trim().parse::<f64>().ok().map(|v| v * k)
                    });
                    ui.add(s);
                });
                })
                .response
                .on_disabled_hover_text("A kinetic strike's yield is its projectile's motion: set it below");
                // (A fissure charge's dart always goes in from the ground; a
                // kinetic strike comes down from orbit.)
                let dart = p.charge == Charge::Fissure || kinetic;
                ui.add_enabled_ui(!dart, |ui| {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut p.depth, Depth::Buried, "Buried").on_hover_text("As deep as a sapper buries it");
                        ui.radio_value(&mut p.depth, Depth::Ground, "On the ground");
                        ui.radio_value(&mut p.depth, Depth::Air, "In the air").on_hover_text("150 m up");
                    })
                })
                .response
                .on_disabled_hover_text(if kinetic { "It comes down from orbit: how deep it gets is up to its shape and speed" } else { "Its dart drives itself in from the ground" });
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
                if p.charge == Charge::Kinetic {
                    projectile(ui, &mut p.imp);
                }
                if p.charge == Charge::Ion {
                    ion_beam(ui, &mut p.beam);
                }
                ui.checkbox(&mut p.mirv, "MIRV: send many").on_hover_text("Many of them at once, spread along the ground, at heights, a little apart in time");
                if p.mirv {
                    let air_ok = p.charge != Charge::Fissure && p.charge != Charge::Kinetic;
                    mirv(ui, &mut p.salvo, air_ok);
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let b = egui::Button::new(egui::RichText::new("DETONATE").strong().color(egui::Color32::WHITE)).fill(egui::Color32::from_rgb(170, 30, 25)).min_size(egui::vec2(120.0, 30.0));
                if ui.add_enabled(!counting, b).on_hover_text("Fires at the ground under the middle of the screen (B)").clicked() {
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
    // B fires too (unless typing in a box).
    if !counting && !ctx.egui_wants_keyboard_input() && ctx.input(|i| i.key_pressed(egui::Key::B)) {
        detonate(&mut p, &run, &view, &body, now);
    }
    // The countdown, big in the middle of the screen.
    let big = p.count.map(|c| format!("{:.0}", (count_s(c.blast.kt) - (now - c.began)).ceil().clamp(1.0, count_s(c.blast.kt))));
    if let Some(t) = big {
        egui::Area::new(egui::Id::new("blast-count")).anchor(egui::Align2::CENTER_TOP, [0.0, 60.0]).interactable(false).show(ctx, |ui| {
            ui.label(egui::RichText::new(t).size(96.0).strong().color(egui::Color32::from_rgb(255, 80, 60)));
        });
    }
    Ok(())
}

/// An ion cannon's beam on the panel: power, width, time on target, angle
/// and which way it leans, its pulses, and how fast it sweeps; and how fast
/// it bores (see dft_sim units/ion.rs).
fn ion_beam(ui: &mut egui::Ui, b: &mut dft_sim::swarm::IonBeam) {
    ui.horizontal(|ui| {
        ui.label("Intensity");
        ui.add(egui::Slider::new(&mut b.power_gw, 100.0..=1_000_000.0).logarithmic(true).custom_formatter(|v, _| if v >= 1.0e6 { format!("{:.1} PW", v / 1.0e6) } else if v >= 1000.0 { format!("{:.1} TW", v / 1000.0) } else { format!("{v:.0} GW") })).on_hover_text("The beam's power: how hard and fast it bores");
    });
    ui.horizontal(|ui| {
        ui.label("Thickness");
        ui.add(egui::Slider::new(&mut b.width_m, 1.0..=100.0).logarithmic(true).custom_formatter(|v, _| format!("{v:.0} m"))).on_hover_text("How wide the beam is: a wider shaft, bored slower");
    });
    ui.horizontal(|ui| {
        ui.label("Duration");
        ui.add(egui::Slider::new(&mut b.dur_s, 1.0..=300.0).logarithmic(true).custom_formatter(|v, _| format!("{v:.0} s"))).on_hover_text("How long it stays on target");
    });
    ui.horizontal(|ui| {
        ui.label("Angle");
        ui.add(egui::Slider::new(&mut b.angle_deg, 10.0..=90.0).custom_formatter(|v, _| format!("{v:.0}°"))).on_hover_text("Over the level: 90° straight down");
        ui.radio_value(&mut b.heading, -1.0, "◀");
        ui.radio_value(&mut b.heading, 1.0, "▶");
    });
    ui.horizontal(|ui| {
        ui.label("Pulses");
        ui.add(egui::Slider::new(&mut b.period_s, 0.2..=3.0).custom_formatter(|v, _| format!("every {v:.1} s")));
        ui.add(egui::Slider::new(&mut b.duty, 0.1..=1.0).custom_formatter(|v, _| if v >= 0.999 { "steady".into() } else { format!("{:.0}% on", v * 100.0) }));
    });
    ui.horizontal(|ui| {
        ui.label("Sweep");
        ui.add(egui::Slider::new(&mut b.sweep_mps, -40.0..=40.0).custom_formatter(|v, _| if v.abs() < 0.5 { "none".into() } else { format!("{v:.0} m/s") })).on_hover_text("Moving along the ground as it fires: a trench");
    });
    let a = std::f64::consts::PI * b.width_m * b.width_m / 4.0;
    let rate = b.ground_w() / (a * 2700.0 * (0.3 * 8.0e6 + 0.7 * 1.6e6));
    ui.label(format!("bores about {:.0} m/s into rock, {:.0} m in all", rate, rate * b.dur_s));
}

/// A kinetic strike's projectile on the panel: mass, speed, shape,
/// material, angle and which way it comes from, and what they make (its
/// yield, its size, how far it gets into rock).
fn projectile(ui: &mut egui::Ui, imp: &mut dft_sim::swarm::Impactor) {
    let mass = |v: f64| {
        if v >= 1e9 {
            format!("{:.1} Mt", v / 1e9)
        } else if v >= 1e6 {
            format!("{:.1} kt", v / 1e6)
        } else if v >= 1e3 {
            format!("{:.1} t", v / 1e3)
        } else {
            format!("{v:.0} kg")
        }
    };
    ui.horizontal(|ui| {
        ui.label("Mass");
        ui.add(egui::Slider::new(&mut imp.mass_kg, 10.0..=1.0e13).logarithmic(true).custom_formatter(|v, _| mass(v)));
    });
    let mut kmps = imp.speed_mps / 1000.0;
    ui.horizontal(|ui| {
        ui.label("Speed");
        ui.add(egui::Slider::new(&mut kmps, 1.0..=72.0).logarithmic(true).custom_formatter(|v, _| format!("{v:.1} km/s")));
    });
    imp.speed_mps = kmps * 1000.0;
    ui.horizontal(|ui| {
        ui.label("Shape");
        ui.add(egui::Slider::new(&mut imp.aspect, 1.0..=30.0).logarithmic(true).custom_formatter(|v, _| if v < 1.5 { "slug".into() } else { format!("rod {v:.0}:1") }))
            .on_hover_text("Length over width: a stubby slug stays near the top; a long rod goes in deep and goes off underground");
    });
    ui.horizontal(|ui| {
        ui.label("Made of");
        let now = MATERIALS.iter().min_by(|a, b| (a.1 - imp.density).abs().total_cmp(&(b.1 - imp.density).abs())).map_or("?", |m| m.0);
        egui::ComboBox::from_id_salt("kinetic-mat").selected_text(now).width(100.0).show_ui(ui, |ui| {
            for (name, d) in MATERIALS {
                ui.selectable_value(&mut imp.density, d, name);
            }
        });
    });
    ui.horizontal(|ui| {
        ui.label("Angle");
        ui.add(egui::Slider::new(&mut imp.angle_deg, 10.0..=90.0).custom_formatter(|v, _| format!("{v:.0}°"))).on_hover_text("Over the level: 90° straight down. Shallow strikes throw downrange");
        ui.radio_value(&mut imp.heading, -1.0, "◀");
        ui.radio_value(&mut imp.heading, 1.0, "▶");
    });
    let (w, l) = imp.size_m();
    ui.label(format!("= {}: {:.1} m long, {:.1} m wide, into rock {:.0} m", label(imp.kt()), l, w, imp.penetration_m(2_700.0)));
}

/// A salvo on the panel: how many, how far apart, how high (charges that
/// can go off in the air), over how long, and how they lie.
fn mirv(ui: &mut egui::Ui, s: &mut dft_sim::swarm::Salvo, air_ok: bool) {
    let mut n = s.count as f64;
    ui.horizontal(|ui| {
        ui.label("Per payload");
        ui.add(egui::Slider::new(&mut n, 1.0..=dft_sim::swarm::SALVO_MAX as f64).integer());
    });
    s.count = n.round() as u32;
    // In sequence: several projectiles from orbit one after another, each
    // with a payload of the above.
    let mut seq = s.waves > 1;
    ui.checkbox(&mut seq, "Sequential").on_hover_text("Several projectiles fired from orbit one after another, each splitting into a payload");
    if seq {
        let mut w = s.waves.max(2) as f64;
        ui.horizontal(|ui| {
            ui.label("Projectiles");
            ui.add(egui::Slider::new(&mut w, 2.0..=dft_sim::swarm::SALVO_WAVES_MAX as f64).integer());
        });
        s.waves = w.round() as u32;
        ui.horizontal(|ui| {
            ui.label("Delay between");
            ui.add(egui::Slider::new(&mut s.interval_s, 0.1..=30.0).logarithmic(true).custom_formatter(|v, _| format!("{v:.1} s")));
        });
        let total = (s.waves * s.count.max(1)).min(dft_sim::swarm::SALVO_TOTAL_MAX);
        ui.label(format!("{total} in all"));
    } else {
        s.waves = 1;
    }
    ui.horizontal(|ui| {
        ui.label(if s.waves > 1 { "Payload spread" } else { "Spread" });
        ui.add(egui::Slider::new(&mut s.spread_m, 0.0..=50_000.0).logarithmic(true).custom_formatter(|v, _| if v >= 1000.0 { format!("±{:.1} km", v / 1000.0) } else { format!("±{v:.0} m") }));
    });
    ui.add_enabled_ui(air_ok, |ui| {
        ui.horizontal(|ui| {
            ui.label("Heights");
            ui.add(egui::DragValue::new(&mut s.height_min_m).range(0.0..=20_000.0).speed(10.0).suffix(" m"));
            ui.label("to");
            ui.add(egui::DragValue::new(&mut s.height_max_m).range(0.0..=20_000.0).speed(10.0).suffix(" m"));
        })
        .response
        .on_hover_text("Each goes off at a height between the two (0: as set above, on or in the ground)");
    })
    .response
    .on_disabled_hover_text("These come down onto the ground (kinetic) or go in from it (fissure)");
    ui.horizontal(|ui| {
        ui.label("Over");
        ui.add(egui::Slider::new(&mut s.stagger_s, 0.0..=20.0).custom_formatter(|v, _| format!("{v:.1} s")));
        egui::ComboBox::from_id_salt("salvo-pattern").selected_text(s.pattern.name()).width(80.0).show_ui(ui, |ui| {
            for pt in dft_sim::swarm::Pattern::ALL {
                ui.selectable_value(&mut s.pattern, pt, pt.name());
            }
        });
    });
}

/// The Detonate button (or B): the charge goes off at once over the ground
/// under the middle of the screen (a kinetic strike and a salvo are called
/// in, arriving a moment later).
fn detonate(p: &mut Panel, run: &Run, view: &View, body: &crate::Body, now: f64) {
    let _ = (body, now);
    p.note = None;
    let spot = (view.x, view.y);
    {
        {
            let depth_m = match p.depth {
                Depth::Buried => None,
                Depth::Ground => Some(0.0),
                Depth::Air => Some(-AIR_M),
            };
            // (A kinetic strike: its yield from its projectile, called in to
            // hit when the countdown ends.)
            let ion = p.charge == Charge::Ion;
            let kinetic = p.charge == Charge::Kinetic;
            let kt = if kinetic { p.imp.kt() } else { p.kt };
            let blast = crate::sim::TestBlast {
                kt,
                depth_m: if kinetic || ion { Some(0.0) } else { depth_m },
                charge: p.charge,
                at: Some(spot),
                impact: kinetic.then_some(p.imp),
                lead_s: if kinetic || ion { KINETIC_LEAD_S } else { 0.0 },
                salvo: p.mirv.then_some(p.salvo).filter(|_| !ion),
                ion: ion.then_some(p.beam),
            };
            // A kinetic strike or a salvo is called in (the simulation sets
            // each off as it arrives); anything else goes off now.
            let mut c = run.0.control.lock();
            if kinetic || ion || blast.salvo.is_some() {
                c.prime = Some((blast, view.mpp));
            } else {
                c.blast = Some(blast);
            }
            drop(c);
        }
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
    if let Some(imp) = b.impact {
        p.imp = imp;
    }
    if let Some(s) = o.salvo {
        p.mirv = true;
        p.salvo = s;
    }
    detonate(&mut p, &run, &view, &body, time.elapsed_secs_f64());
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
        // (A kinetic strike was called in when the countdown began: the
        // simulation sets it off when it arrives.)
        if c.blast.charge != Charge::Kinetic && c.blast.ion.is_none() && c.blast.salvo.is_none() {
            run.0.control.lock().blast = Some(c.blast);
        }
        p.count = None;
    } else {
        p.count = Some(c);
    }
}
