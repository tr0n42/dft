//! The swarm's readouts, top right (Benjamin, 29 Dec: "represent mass accumulated as a growing bar
//! as opposed to a number. represent energy as a bar with it's origin at the center and represent a
//! deficiency or excess as the bar moves up and down that bar. Also show the total mass collected
//! and energey stored next to each bar with deatils of the economy when you mouse over the
//! appropriate sections").
//!
//! Since 29 Dec a strip along the top of the screen, as Total Annihilation's (Benjamin: "make the
//! bars line the top of the screen like they do in Total Annihilation"): the game's clock at its
//! left, then MATTER and ENERGY, each a bar across its half with its numbers beside it.
//!
//! MATTER: a bar filling toward the body's whole mass, stacked by where the swarm's matter is
//! (stockpile, on its way up, parts, cutters, haulers, the mother swarm's own body); its total
//! beside it. ENERGY: a bar whose middle is balance, filling right for a surplus and left for a
//! deficit (the share of the flow that is surplus or deficit), the reserve as a thin gauge along
//! its foot; the energy stored and the net power beside it. Hover a section for its numbers; click a
//! bar for the full table (stockpile.rs). Energy in megajoules, power in megawatts (power.rs).
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Hud>().add_systems(EguiPrimaryContextPass, hud);
    }
}

/// Which full tables are open (a click on a bar), and the energy flow eased.
#[derive(Resource, Default)]
pub struct Hud {
    pub matter: bool,
    pub energy: bool,
    net: f64,
    flow: f64,
    last: f64,
}

const NAMES: [&str; 6] = ["STOCKPILE", "ON ITS WAY UP", "PARTS", "CUTTERS", "HAULERS", "MOTHER SWARM"];
/// How many elements get a section of their own (Benjamin, 29 Dec: "divide the bar into the top few
/// elements present in the swarm or swarm storage"); the rest share one, and what is already
/// built into the swarm (parts, cutters, haulers, the mother swarm's body) another.
const TOP: usize = 5;
const ELEMENT_COLOURS: [[u8; 3]; TOP] = [[206, 166, 96], [108, 168, 204], [172, 122, 194], [122, 184, 120], [204, 120, 98]];
const OTHER: [u8; 3] = [128, 128, 136];
const BUILT: [u8; 3] = [72, 72, 84];
const SURPLUS: egui::Color32 = egui::Color32::from_rgb(110, 210, 150);
const DEFICIT: egui::Color32 = egui::Color32::from_rgb(236, 92, 70);
const RESERVE: egui::Color32 = egui::Color32::from_rgb(240, 196, 108);
const DIM: egui::Color32 = egui::Color32::from_rgb(150, 150, 146);

/// The strip's height (px) at this window's size, and its bars' thickness.
fn strip(ctx: &egui::Context) -> (f32, f32) {
    let px = crate::blockfont::panel_size(ctx);
    ((px * 2.0).round(), (px * 0.85).round().max(9.0))
}

/// Where the space under the strip begins (px from the top): for the panels placed below it.
pub fn below(ctx: &egui::Context) -> f32 {
    strip(ctx).0 + crate::dev::MARGIN
}

/// A mass, short: 302 T, 4.3 KT, 1.83 MT.
pub fn mass(kg: f64) -> String {
    let t = kg / 1000.0;
    if t >= 1e6 {
        format!("{:.2} MT", t / 1e6)
    } else if t >= 1e4 {
        format!("{:.0} KT", t / 1e3)
    } else if t >= 1e3 {
        format!("{:.1} KT", t / 1e3)
    } else if t >= 1.0 {
        format!("{t:.0} T")
    } else {
        format!("{kg:.0} KG")
    }
}

fn rgb(c: [u8; 3]) -> egui::Color32 {
    egui::Color32::from_rgb(c[0], c[1], c[2])
}

/// One section of the matter bar: its short label, its long one, kg, colour.
struct Section {
    short: String,
    long: String,
    kg: f64,
    col: [u8; 3],
}

/// The matter bar's sections: the swarm's top elements (in its stockpile and on their way up), the
/// rest of them, and what is built into the swarm.
fn sections(matter: &[f64; 6], stock: &[f64], transit: &[f64], els: &dft_sim::elements::ElementTable) -> Vec<Section> {
    let n = stock.len().max(transit.len());
    let mut held: Vec<(usize, f64)> = (0..n).map(|i| (i, stock.get(i).copied().unwrap_or(0.0) + transit.get(i).copied().unwrap_or(0.0))).filter(|e| e.1 > 0.0).collect();
    held.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut out: Vec<Section> = held.iter().take(TOP).enumerate().map(|(k, &(i, kg))| {
        let e = els.list.get(i);
        Section { short: e.map_or("?".into(), |e| e.symbol.clone()), long: e.map_or("?".into(), |e| e.name.to_uppercase()), kg, col: ELEMENT_COLOURS[k] }
    }).collect();
    let rest: f64 = held.iter().skip(TOP).map(|e| e.1).sum();
    if rest > 0.0 {
        out.push(Section { short: "".into(), long: format!("{} OTHER ELEMENTS", held.len() - TOP), kg: rest, col: OTHER });
    }
    let built = matter[2] + matter[3] + matter[4] + matter[5];
    if built > 0.0 {
        out.push(Section { short: "".into(), long: "BUILT INTO THE SWARM".into(), kg: built, col: BUILT });
    }
    out
}

fn hud(mut contexts: EguiContexts, run: Option<Res<crate::Run>>, mut hud: ResMut<Hud>, fleet: Res<crate::drones::Fleet>, body: Res<crate::Body>) -> Result {
    if crate::campaign::covering() {
        return Ok(());
    }
    let Some(run) = run else { return Ok(()) };
    let ctx = contexts.ctx_mut()?.clone();
    let (matter, body_kg, consumed, reserve, grid, secs) = {
        let out = run.0.out.lock();
        let secs = sections(&out.stats.matter, &out.stats.stock, &out.stats.transit_els, &body.0.mats.elements);
        (out.stats.matter, out.stats.body_kg, out.stats.consumed, out.stats.energy, out.stats.grid.clone(), secs)
    };
    let (speed, paused) = {
        let c = run.0.control.lock();
        (crate::sim::SPEEDS[c.speed.min(crate::sim::SPEEDS.len() - 1)], c.paused)
    };
    // (The flow eased over ten seconds or so, so the bar breathes instead of flickering.)
    let now = ctx.input(|i| i.time);
    let dt = if hud.last > 0.0 { (now - hud.last).clamp(0.0, 1.0) } else { 1.0 };
    hud.last = now;
    let (made, spent) = grid.as_ref().map_or((0.0, 0.0), |g| (g.made_rate.iter().sum::<f64>(), g.spent_rate.iter().sum::<f64>()));
    let k = (dt / 8.0).min(1.0);
    hud.net += (made - spent - hud.net) * k;
    hud.flow += (made + spent - hud.flow) * k;
    let px = crate::blockfont::panel_size(&ctx);
    let (sh, bh) = strip(&ctx);
    let screen = ctx.content_rect();
    let total: f64 = secs.iter().map(|x| x.kg).sum::<f64>().max(matter.iter().sum());
    let (mut open_matter, mut open_energy) = (false, false);
    egui::Area::new(egui::Id::new("hud-strip")).fixed_pos(screen.min).order(egui::Order::Middle).show(&ctx, |ui| {
        // (A fixed strip the screen's width: the bars are laid out inside it, so their lengths
        // come from it.)
        let rect = egui::Rect::from_min_size(screen.min, egui::vec2(screen.width(), sh));
        ui.painter().rect_filled(rect, 0.0, egui::Color32::from_rgba_unmultiplied(12, 12, 15, 225));
        ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(rect.min.x, rect.max.y - 1.0), rect.max), 0.0, egui::Color32::from_rgb(48, 48, 54));
        let inner = rect.shrink2(egui::vec2(crate::dev::MARGIN, 0.0));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)));
        child.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
        {
            let ui = &mut child;
            {
                // The game's clock and speed.
                let t = fleet.clock.max(0.0);
                ui.label(egui::RichText::new(format!("{}:{:04.1}", (t / 60.0).floor() as u64, t % 60.0)).monospace().strong());
                // (Click: a step faster; right click: back to 1x. Benjamin, 29 Dec: "let me click the
                // time multiplier to raise it by left clicking or set it back to 1x by right
                // clicking". As the number keys and +, unpausing.)
                let sp = ui.add(egui::Label::new(egui::RichText::new(if paused { "PAUSED".into() } else if speed.is_finite() { format!("{speed}x") } else { "MAX".into() }).color(DIM)).sense(egui::Sense::click()));
                let faster = sp.clicked();
                let back = sp.secondary_clicked();
                sp.on_hover_text("CLICK  FASTER    RIGHT-CLICK  1X");
                if faster || back {
                    let mut c = run.0.control.lock();
                    c.speed = if back { 0 } else { (c.speed + 1).min(crate::sim::SPEEDS.len() - 1) };
                    c.paused = false;
                }
                ui.add_space(px * 1.5);
                // Each bar takes what is left of its half once the words are placed.
                let words = px * 16.0;
                let bw = ((ui.available_width() - 2.0 * words - px * 5.0) / 2.0).max(px * 6.0);
                if dft_sim::flag!("DFT_HUDDBG") {
                    eprintln!("huddbg avail {} bw {bw} total {total} body {body_kg} matter {matter:?} made {made} spent {spent} net {} flow {}", ui.available_width(), hud.net, hud.flow);
                }

                // MATTER: filling left to right toward the body's whole mass, in sections by element.
                // (On a square-root scale, so the first percent of a big body shows: 1% is a tenth
                // of the bar; the sections keep their shares of the length.)
                ui.label(egui::RichText::new("MATTER").color(DIM));
                let (r, resp) = ui.allocate_exact_size(egui::vec2(bw, bh), egui::Sense::click());
                let p = ui.painter();
                p.rect_filled(r, 0.0, egui::Color32::from_rgb(26, 26, 30));
                let body = body_kg.max(total).max(1.0);
                let filled = (total / body).sqrt() as f32 * bw;
                let mut x = r.min.x;
                let mut spans = vec![(0.0f32, 0.0f32); secs.len()];
                for (i, sec) in secs.iter().enumerate() {
                    let w = (sec.kg / total.max(1.0)) as f32 * filled;
                    let right = (x + w).min(r.max.x);
                    if w > 0.0 {
                        p.rect_filled(egui::Rect::from_min_max(egui::pos2(x, r.min.y), egui::pos2(right, r.max.y)), 0.0, rgb(sec.col));
                        // (Its symbol on it, where there is room.)
                        if !sec.short.is_empty() && w >= px * 1.8 {
                            p.text(egui::pos2((x + right) * 0.5, r.center().y), egui::Align2::CENTER_CENTER, &sec.short, egui::FontId::proportional((bh * 0.95).max(9.0)), egui::Color32::from_rgb(16, 16, 20));
                        }
                    }
                    spans[i] = (x, right);
                    x = right;
                }
                // (Ticks at a tenth, a quarter and half of the body.)
                for q in [0.1f32, 0.25, 0.5] {
                    let tx = r.min.x + bw * q.sqrt();
                    p.rect_filled(egui::Rect::from_min_max(egui::pos2(tx, r.max.y - 3.0), egui::pos2(tx + 1.0, r.max.y)), 0.0, DIM);
                }
                let at = resp.hover_pos();
                let resp = resp.on_hover_ui_at_pointer(|ui| {
                    let hit = at.and_then(|q| spans.iter().position(|&(l, rr)| q.x >= l && q.x <= rr && rr > l));
                    match hit {
                        Some(i) => {
                            let sec = &secs[i];
                            ui.label(egui::RichText::new(format!("{}  {}", sec.long, mass(sec.kg))).color(rgb(sec.col)).strong());
                            ui.label(egui::RichText::new(format!("{:.0}% OF THE SWARM'S MATTER", 100.0 * sec.kg / total.max(1.0))).color(DIM));
                        }
                        None => {
                            ui.label(egui::RichText::new(format!("THE BODY  {}", mass(body_kg))).strong());
                            ui.label(egui::RichText::new(format!("{:.0}% EATEN", consumed * 100.0)).color(DIM));
                        }
                    }
                    ui.separator();
                    for (i, sec) in secs.iter().enumerate() {
                        ui.label(egui::RichText::new(format!("{:<20} {}", sec.long, mass(sec.kg))).color(if hit == Some(i) { rgb(sec.col) } else { DIM }));
                    }
                    ui.separator();
                    ui.label(egui::RichText::new("WHERE IT IS").color(DIM).size(px * 0.8));
                    for i in 0..6 {
                        if matter[i] > 0.0 {
                            ui.label(egui::RichText::new(format!("{:<14} {}", NAMES[i], mass(matter[i]))).color(DIM).size(px * 0.8));
                        }
                    }
                    ui.label(egui::RichText::new("CLICK  THE FULL STOCKPILE").color(DIM).size(px * 0.8));
                });
                open_matter = resp.clicked();
                ui.label(egui::RichText::new(mass(total)).strong());
                ui.label(egui::RichText::new(format!("/ {}", mass(body_kg))).color(DIM));
                ui.add_space(px * 2.0);

                // ENERGY: balance at its middle, filling right for a surplus and left for a deficit;
                // the reserve a thin gauge along its foot.
                ui.label(egui::RichText::new("ENERGY").color(DIM));
                let (r, resp) = ui.allocate_exact_size(egui::vec2(bw, bh), egui::Sense::click());
                let p = ui.painter();
                p.rect_filled(r, 0.0, egui::Color32::from_rgb(26, 26, 30));
                let mid = r.center().x;
                let f = (hud.net / hud.flow.max(1e-6)).clamp(-1.0, 1.0) as f32;
                let w = f.abs() * bw * 0.5;
                if w >= 1.0 {
                    let (l, rr, col) = if f > 0.0 { (mid, mid + w, SURPLUS) } else { (mid - w, mid, DEFICIT) };
                    p.rect_filled(egui::Rect::from_min_max(egui::pos2(l, r.min.y), egui::pos2(rr, r.max.y - 3.0)), 0.0, col);
                }
                let cap = grid.as_ref().map_or(1.0, |g| g.cap).max(1.0);
                let s = (reserve / cap).clamp(0.0, 1.0) as f32;
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.min.x, r.max.y - 2.0), egui::pos2(r.min.x + s * bw, r.max.y)), 0.0, RESERVE);
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(mid - 1.0, r.min.y - 2.0), egui::pos2(mid + 1.0, r.max.y + 2.0)), 0.0, egui::Color32::from_rgb(220, 220, 214));
                let at = resp.hover_pos();
                let resp = resp.on_hover_ui_at_pointer(|ui| {
                    let Some(g) = &grid else {
                        ui.label("NO ENERGY BOOKS");
                        return;
                    };
                    let right = at.is_some_and(|q| q.x >= mid);
                    if right {
                        ui.label(egui::RichText::new(format!("MADE  {}", crate::power::power(made, false))).color(SURPLUS).strong());
                        for (n, v) in dft_sim::energy::SOURCE_NAMES.iter().zip(g.made_rate) {
                            if v > 0.0 {
                                ui.label(egui::RichText::new(format!("{:<16} {}", n.to_uppercase(), crate::power::power(v, false))).color(DIM));
                            }
                        }
                        if made <= 0.0 {
                            ui.label(egui::RichText::new("NOTHING MAKES ENERGY HERE").color(DIM));
                        }
                    } else {
                        ui.label(egui::RichText::new(format!("SPENT  {}", crate::power::power(spent, false))).color(DEFICIT).strong());
                        for (n, v) in dft_sim::energy::USE_NAMES.iter().zip(g.spent_rate) {
                            if v > 0.0 {
                                ui.label(egui::RichText::new(format!("{:<16} {}", n.to_uppercase(), crate::power::power(v, false))).color(DIM));
                            }
                        }
                    }
                    ui.separator();
                    ui.label(egui::RichText::new(format!("NET  {}", crate::power::power(hud.net, true))).color(if hud.net >= 0.0 { SURPLUS } else { DEFICIT }));
                    ui.label(egui::RichText::new(format!("STORED  {} OF {}", crate::power::energy(reserve), crate::power::energy(g.cap))).color(RESERVE));
                    ui.label(egui::RichText::new("CLICK  THE FULL BOOKS").color(DIM).size(px * 0.8));
                });
                open_energy = resp.clicked();
                let stored = ui.label(egui::RichText::new(crate::power::energy(reserve)).strong());
                ui.label(egui::RichText::new(crate::power::power(hud.net, true)).color(if hud.net >= 0.0 { SURPLUS } else { DEFICIT }));
                if let Some(g) = &grid {
                    stored.on_hover_ui(|ui| {
                        ui.label(egui::RichText::new(format!("STORED  {} OF {}", crate::power::energy(reserve), crate::power::energy(g.cap))).color(RESERVE).strong());
                        if g.digesting > 0.0 {
                            ui.label(egui::RichText::new(format!("STILL DIGESTING  {}", crate::power::energy(g.digesting))).color(DIM));
                        }
                        if g.wasted_rate > 0.0 {
                            ui.label(egui::RichText::new(format!("WASTED, FULL  {}", crate::power::power(g.wasted_rate, false))).color(DIM));
                        }
                        if g.stall < 1.0 {
                            ui.label(egui::RichText::new(format!("IN DEBT: BUILDING AT {:.0}%", g.stall * 100.0)).color(DEFICIT));
                        }
                        if hud.net < 0.0 && reserve > 0.0 {
                            let secs = reserve / -hud.net;
                            ui.label(egui::RichText::new(format!("EMPTY IN {}:{:02}", (secs / 60.0) as u64, (secs % 60.0) as u64)).color(DIM));
                        }
                    });
                }
            }
        }
        ui.allocate_rect(rect, egui::Sense::hover());
    });
    if open_matter {
        hud.matter = !hud.matter;
    }
    if open_energy {
        hud.energy = !hud.energy;
    }
    Ok(())
}
