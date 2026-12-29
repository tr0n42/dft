//! The Watch panel (Benjamin, 26 Nov): a button for each specialist. One
//! click makes one at once (free, sent to the best work there is for it
//! now) and the camera glides to it, zooms in and follows it. Dragging or
//! panning the view lets go; the wheel still zooms, about the unit. If the
//! unit can't be made (no magma for a heat sink, no plants for a
//! forester...), the panel says why.
//!
//! The sapper (Benjamin, 7 Dec): its yield box sets its charge (10 kt by
//! default; type "500 kt", "2 mt"...), and it is sent to the ground under
//! the middle of the screen, no flock needed.
use crate::Run;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use dft_sim::production::Unit;

pub struct WatchPlugin;

impl Plugin for WatchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Watch>().add_systems(EguiPrimaryContextPass, panel).add_systems(Update, (press, press_sapper, press_blast, press_collapse, answer));
    }
}

#[derive(Resource)]
struct Watch {
    /// The next sapper's yield (kt).
    sapper_kt: f64,
    /// Asked for and not answered yet.
    asked: Option<Unit>,
    /// The next Accumulator's device (0 the furnace .. 4 the black hole).
    acc_tier: u8,
    /// An Accumulator asked for and not answered yet.
    acc_asked: bool,
    /// The last answer that wasn't a unit to follow, and when (real s).
    note: Option<(String, f64)>,
}

impl Default for Watch {
    fn default() -> Watch {
        Watch { sapper_kt: 10.0, asked: None, acc_tier: 0, acc_asked: false, note: None }
    }
}

/// A sapper's yield: from 1 kt to 100 Mt.
const SAPPER_KT: std::ops::RangeInclusive<f64> = 1.0..=100_000.0;

fn kt_label(kt: f64) -> String {
    if kt >= 1000.0 {
        let mt = kt / 1000.0;
        if mt >= 10.0 { format!("{mt:.0} Mt") } else { format!("{mt:.1} Mt") }
    } else {
        format!("{kt:.0} kt")
    }
}

fn kt_parse(t: &str) -> Option<f64> {
    let t = t.trim().to_ascii_lowercase();
    let (n, k) = if let Some(n) = t.strip_suffix("mt") {
        (n, 1000.0)
    } else {
        (t.strip_suffix("kt").unwrap_or(&t), 1.0)
    };
    n.trim().parse::<f64>().ok().map(|v| v * k)
}

/// The buttons, in the order the units go into the ground.
const KINDS: [(Unit, &str); 5] = [(Unit::Sapper, "Sapper"), (Unit::Tunneler, "Tunneler"), (Unit::HeatSink, "Heat sink"), (Unit::Forester, "Forester"), (Unit::Abductor, "Abductor")];

/// The Accumulator's devices, in economy.toml's order ([[accumulator.device]]).
const DEVICES: [&str; 5] = ["Furnace", "Fission", "Fusion", "Antimatter", "Black hole"];

/// How long a note stays up (s).
const NOTE_S: f64 = 8.0;

#[allow(clippy::too_many_arguments)]
fn panel(mut contexts: EguiContexts, run: Option<Res<Run>>, mut watch: ResMut<Watch>, mut cam: ResMut<crate::camera::Camera>, view: Res<crate::view::View>, time: Res<Time<Real>>, fleet: Res<crate::drones::Fleet>, mut clip: ResMut<crate::tape::Clip>) -> Result {
    // (Not over the campaign's screens: campaign.rs.)
    if crate::campaign::covering() {
        return Ok(());
    }
    let Some(run) = run else { return Ok(()) };
    let ctx = contexts.ctx_mut()?;
    let now = time.elapsed_secs_f64();
    // The simulation stopped on a fault: said plainly, in the middle.
    if let Some(msg) = crate::sim::dead() {
        egui::Area::new(egui::Id::new("sim-dead")).anchor(egui::Align2::CENTER_TOP, [0.0, 60.0]).show(ctx, |ui| {
            egui::Frame::popup(ui.style()).show(ui, |ui| {
                ui.label(egui::RichText::new("The simulation has stopped on a fault. The game cannot go on.").color(egui::Color32::from_rgb(240, 80, 70)).strong());
                ui.label(format!("What it said: {msg}"));
                ui.label("Nothing more will be saved, so the last good save is safe. Close the game and start it again; the newest file in the logs folder has the details for Claude.");
            });
        });
    }
    // The game's clock and speed, top left (Benjamin, 14 Dec: "a timer up in the bottom left of the
    // screen along with a record button"; moved to the top left on 29 Dec, the run tree keeping the
    // bottom left, and the Record button into the debug panels: "rearrange all the UI elements to
    // provide a more streamlined UX in general").
    let m = crate::dev::MARGIN;
    egui::Area::new(egui::Id::new("clock")).anchor(egui::Align2::LEFT_TOP, [m, m]).show(ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.horizontal(|ui| {
                let t = fleet.clock.max(0.0);
                ui.label(egui::RichText::new(format!("{}:{:04.1}", (t / 60.0).floor() as u64, t % 60.0)).monospace().strong());
                let speed = crate::sim::SPEEDS[run.0.control.lock().speed.min(crate::sim::SPEEDS.len() - 1)];
                let paused = run.0.control.lock().paused;
                ui.label(egui::RichText::new(if paused { "PAUSED".into() } else if speed.is_finite() { format!("{speed}x") } else { "max".into() }).weak());
            });
        });
    });
    // (Everything below is for testing: only with the debug panels open, dev.rs.)
    if !crate::dev::debug() {
        return Ok(());
    }
    egui::Window::new("Watch a unit")
        .id(egui::Id::new("watch-window"))
        .collapsible(true)
        .resizable(false)
        // (Over the debug bug, bottom right.)
        .anchor(egui::Align2::RIGHT_BOTTOM, [-m, -48.0])
        .show(ctx, |ui| {
            // The Record button (tape.rs `Clip`; F7 does the same).
            ui.horizontal(|ui| {
                let (text, colour) = if clip.on { (format!("Stop  {:.0} s", clip.seconds()), egui::Color32::from_rgb(240, 80, 70)) } else { ("Record".to_string(), egui::Color32::from_rgb(200, 200, 200)) };
                if ui.button(egui::RichText::new(text).color(colour)).on_hover_text("Records the screen (ten frames a second) and the game's own recording into logs/clips, for Claude to go through. F7 does the same.").clicked() {
                    clip.press();
                }
                if let Some((said, at)) = &clip.note {
                    if at.elapsed().as_secs_f64() < 12.0 {
                        ui.label(egui::RichText::new(format!("saved: {said}")).small());
                    }
                }
            });
            ui.separator();
            ui.horizontal(|ui| {
                for (u, label) in KINDS {
                    let busy = watch.asked.is_some();
                    let following = cam.follow.is_some_and(|f| f.kind == u);
                    let b = egui::Button::new(label).selected(following);
                    let hint = if u == Unit::Sapper { "Make a sapper now with the yield below, send it to the ground under the middle of the screen, and follow it".to_string() } else { format!("Make a {} now and follow it", u.name()) };
                    if ui.add_enabled(!busy, b).on_hover_text(hint).clicked() {
                        if u == Unit::Sapper {
                            run.0.control.lock().sapper = Some((watch.sapper_kt, (view.x, view.y)));
                        } else {
                            run.0.control.lock().summon = Some(u);
                        }
                        watch.asked = Some(u);
                        watch.note = None;
                    }
                }
            });
            // The Accumulator, its device picked first (Benjamin, 20 Dec: "let me choose an
            // accumulator and then its type"): dropped from the mother swarm over the middle
            // of the screen, the camera on it as it comes down.
            ui.horizontal(|ui| {
                ui.label("Accumulator");
                egui::ComboBox::from_id_salt("acc-device").selected_text(DEVICES[watch.acc_tier as usize]).show_ui(ui, |ui| {
                    for (i, d) in DEVICES.iter().enumerate() {
                        ui.selectable_value(&mut watch.acc_tier, i as u8, *d);
                    }
                });
                let busy = watch.acc_asked || watch.asked.is_some();
                if ui.add_enabled(!busy, egui::Button::new("Drop")).on_hover_text("Drop an Accumulator with this device from the mother swarm over the middle of the screen, and watch it land. Pan or drag to let go of it").clicked() {
                    run.0.control.lock().drop_acc = Some((watch.acc_tier, (view.x, view.y)));
                    watch.acc_asked = true;
                    watch.note = None;
                }
            });
            ui.horizontal(|ui| {
                ui.label("Sapper yield");
                let s = egui::Slider::new(&mut watch.sapper_kt, SAPPER_KT).logarithmic(true).custom_formatter(|v, _| kt_label(v)).custom_parser(kt_parse);
                ui.add(s).on_hover_text("Drag, or click the number and type (\"50 kt\", \"2 mt\"). Bigger charges are buried deeper: 46 m times the cube root of the kt");
            });
            if let Some(f) = cam.follow {
                ui.horizontal(|ui| {
                    let gone = f.lost_at.is_some();
                    ui.label(if gone { format!("The {} is gone.", f.kind.name()) } else { format!("Following the {}. Drag or pan to let go.", f.kind.name()) });
                    if ui.small_button("let go").clicked() {
                        cam.follow = None;
                        cam.manual(now);
                    }
                });
            } else if cam.on_acc {
                ui.horizontal(|ui| {
                    ui.label("Watching the Accumulator. Drag or pan to let go.");
                    if ui.small_button("let go").clicked() {
                        cam.on_acc = false;
                        cam.manual(now);
                    }
                });
            } else if watch.acc_asked {
                ui.label("Dropping an Accumulator...");
            } else if let Some(u) = watch.asked {
                ui.label(format!("Making a {}...", u.name()));
            }
            if let Some((n, t)) = &watch.note {
                if now - t < NOTE_S {
                    ui.colored_label(egui::Color32::from_rgb(240, 170, 90), n);
                }
            }
        });
    Ok(())
}

/// With --summon: press that unit's button once, 30 game seconds in.
fn press(o: Res<crate::Options>, run: Option<Res<Run>>, mut watch: ResMut<Watch>, mut done: Local<bool>) {
    let (Some(name), Some(run)) = (&o.summon, run) else { return };
    // (DFT_SUMMON_AT=<game s>: pressed then instead, for a swarm that has had time to grow.)
    let at = std::env::var("DFT_SUMMON_AT").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(30.0);
    if *done || run.0.out.lock().stats.time < at {
        return;
    }
    *done = true;
    let Some(&(u, _)) = KINDS.iter().find(|(u, _)| !name.is_empty() && u.name().replace(['-', ' '], "").starts_with(&name.replace(['-', ' '], ""))) else {
        watch.note = Some((format!("--summon: no unit called {name}"), 0.0));
        return;
    };
    run.0.control.lock().summon = Some(u);
    watch.asked = Some(u);
}

/// With --test-sapper: one sent under the middle of the view 2 game s in,
/// the game run as fast as it goes until it is armed, then at 1x.
fn press_sapper(o: Res<crate::Options>, run: Option<Res<Run>>, view: Res<crate::view::View>, mut step: Local<u8>) {
    let (Some(kt), Some(run)) = (o.test_sapper, run) else { return };
    let (t, armed) = {
        let out = run.0.out.lock();
        (out.stats.time, out.stats.sapper_armed)
    };
    // (DFT_SAPPER_AT=<game s>: sent then instead, the game fast until then:
    // a sapper into a swarm that has had time to grow.)
    let at_s = std::env::var("DFT_SAPPER_AT").ok().and_then(|v| v.parse::<f64>().ok()).unwrap_or(2.0);
    if *step == 0 && t < at_s && at_s > 2.0 {
        run.0.control.lock().speed = crate::sim::SPEEDS.len() - 1;
    }
    if *step == 0 && t >= at_s {
        *step = 1;
        let mut c = run.0.control.lock();
        let at = o.view.map_or((view.x, view.y), |v| (v.0, v.1));
        c.sapper = Some((kt, at));
        // (DFT_SHOT_SEND=1: at 1x throughout, the pictures from now: to film
        // it coming in.)
        if std::env::var_os("DFT_SHOT_SEND").is_none() {
            c.speed = crate::sim::SPEEDS.len() - 1;
        }
    } else if *step == 1 && armed {
        *step = 2;
        run.0.control.lock().speed = 0;
        let at = run.0.out.lock().units.iter().find(|u| u.kind == Unit::Sapper && u.state == 3).map(|u| u.to);
        eprintln!("test sapper: armed at game {t:.1}, at {at:?}");
    }
}

/// With --test-blast: the charge goes off once, 2 game seconds after --run-s.
/// With --test-collapse: the ground falls in once, 2 game seconds after
/// --run-s.
fn press_collapse(o: Res<crate::Options>, run: Option<Res<Run>>, mut done: Local<bool>) {
    let (Some(k), Some(run)) = (o.test_collapse, run) else { return };
    if *done || run.0.out.lock().stats.time < o.run_s.unwrap_or(30.0) + 2.0 {
        return;
    }
    *done = true;
    run.0.control.lock().collapse = Some(k);
}

/// Further --test-blast charges after it, 5 game s apart, each 400 m
/// further along the view (from --view; else under the middle). Each is
/// first counted down as the panel's are (`blast::count_s`), its crater
/// worked out meanwhile (see `Control::prime`).
fn press_blast(o: Res<crate::Options>, run: Option<Res<Run>>, view: Res<crate::view::View>, mut done: Local<usize>, mut primed: Local<usize>) {
    let (Some(b), Some(run)) = (o.test_blast, run) else { return };
    // (With the blast panel, the panel presses its own button.)
    let k = *done;
    if o.blast_panel || k > o.more_blasts.len() {
        return;
    }
    let due = o.run_s.unwrap_or(30.0) + 2.0 + 5.0 * k as f64;
    let now = run.0.out.lock().stats.time;
    let mut b = if k == 0 { b } else { o.more_blasts[k - 1] };
    if k > 0 {
        if let Some((x, y, _)) = o.view {
            let r = x.hypot(y).max(1.0);
            let s = 400.0 * k as f64 * if k % 2 == 1 { 1.0 } else { -1.0 };
            b.at = Some((x - y / r * s, y + x / r * s));
        }
    }
    // A kinetic strike or a salvo is called in once, to arrive when the
    // countdown ends, as the panel's button does; the simulation sets it
    // off itself. (Until 8 Dec it was called in with no lead, hitting at
    // once, and then struck again at the countdown's end: every film of a
    // kinetic strike was two strikes 5 s apart on the same spot.)
    let called = b.salvo.is_some() || b.ion.is_some() || (b.charge == dft_sim::charge::Charge::Kinetic && b.impact.is_some());
    if *primed == k && now >= due - crate::blast::count_s(b.kt) {
        *primed += 1;
        let mut p = b;
        if called {
            p.lead_s = (due - now).max(0.0);
        }
        run.0.control.lock().prime = Some((p, view.mpp));
        if called {
            *done += 1;
            return;
        }
    }
    if now < due {
        return;
    }
    *done += 1;
    run.0.control.lock().blast = Some(b);
}

/// The simulation's answer: follow the new unit, or say why there is none.
fn answer(o: Res<crate::Options>, run: Option<Res<Run>>, mut watch: ResMut<Watch>, mut cam: ResMut<crate::camera::Camera>, view: Res<crate::view::View>, time: Res<Time<Real>>) {
    let Some(run) = run else { return };
    let dropped = run.0.out.lock().acc_dropped.take();
    if let Some(r) = dropped {
        watch.acc_asked = false;
        match r {
            Ok(id) => {
                cam.look_at_acc(id);
                watch.note = None;
            }
            Err(why) => watch.note = Some((format!("{why}."), time.elapsed_secs_f64())),
        }
    }
    let Some((u, r)) = run.0.out.lock().summoned.take() else { return };
    watch.asked = None;
    let now = time.elapsed_secs_f64();
    match r {
        Ok(_) if o.test_sapper.is_some() => watch.note = None,
        Ok(id) => {
            cam.on_acc = false;
            cam.follow = Some(crate::camera::Follow::new(id, u, now, &view));
            watch.note = None;
        }
        Err(why) => {
            let mut why = why;
            if let Some(c) = why.get_mut(0..1) {
                c.make_ascii_uppercase();
            }
            watch.note = Some((format!("{why}."), now));
        }
    }
}
