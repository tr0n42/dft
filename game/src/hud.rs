//! The swarm's readouts, top right (Benjamin, 29 Dec: "represent mass accumulated as a growing bar
//! as opposed to a number. represent energy as a bar with it's origin at the center and represent a
//! deficiency or excess as the bar moves up and down that bar. Also show the total mass collected
//! and energey stored next to each bar with deatils of the economy when you mouse over the
//! appropriate sections").
//!
//! MATTER: a bar filling toward the body's whole mass, stacked by where the swarm's matter is
//! (stockpile, on its way up, parts, cutters, haulers, the mother swarm's own body); its total
//! beside it. ENERGY: a bar whose middle is balance, filling up for a surplus and down for a
//! deficit (the share of the flow that is surplus or deficit), the reserve as a thin gauge at its
//! edge; the energy stored and the net power beside it. Hover a section for its numbers; click a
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
const COLOURS: [[u8; 3]; 6] = [[150, 140, 172], [205, 200, 186], [204, 162, 82], [92, 172, 160], [92, 124, 196], [124, 94, 156]];
const SURPLUS: egui::Color32 = egui::Color32::from_rgb(110, 210, 150);
const DEFICIT: egui::Color32 = egui::Color32::from_rgb(236, 92, 70);
const RESERVE: egui::Color32 = egui::Color32::from_rgb(240, 196, 108);
const DIM: egui::Color32 = egui::Color32::from_rgb(150, 150, 146);

/// The bars' height and width (px) at this window's size.
fn bar_size(ctx: &egui::Context) -> (f32, f32) {
    let px = crate::blockfont::panel_size(ctx);
    ((px * 5.5).round(), (px * 0.9).round().max(10.0))
}

/// Where the space under the readouts begins (px from the top): for the panels placed below them.
pub fn below(ctx: &egui::Context) -> f32 {
    let px = crate::blockfont::panel_size(ctx);
    crate::dev::MARGIN + bar_size(ctx).0 + px * 1.6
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

fn hud(mut contexts: EguiContexts, run: Option<Res<crate::Run>>, mut hud: ResMut<Hud>) -> Result {
    if crate::campaign::covering() {
        return Ok(());
    }
    let Some(run) = run else { return Ok(()) };
    let ctx = contexts.ctx_mut()?.clone();
    let (matter, body_kg, consumed, reserve, grid) = {
        let out = run.0.out.lock();
        (out.stats.matter, out.stats.body_kg, out.stats.consumed, out.stats.energy, out.stats.grid.clone())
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
    let (bh, bw) = bar_size(&ctx);
    let total: f64 = matter.iter().sum();
    let m = crate::dev::MARGIN;
    let (mut open_matter, mut open_energy) = (false, false);
    egui::Area::new(egui::Id::new("hud-bars")).anchor(egui::Align2::RIGHT_TOP, [-m, m]).show(&ctx, |ui| {
        egui::Frame::popup(ui.style()).show(ui, |ui| {
            ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
            ui.horizontal(|ui| {
                // MATTER: the bar, stacked from the bottom, full at the body's whole mass. (On a
                // square-root scale, so the first percent of a big body shows: 1% is a tenth of
                // the bar; the sections keep their shares of the height.)
                let (r, resp) = ui.allocate_exact_size(egui::vec2(bw, bh), egui::Sense::click());
                let p = ui.painter();
                p.rect_filled(r, 0.0, egui::Color32::from_rgb(22, 22, 26));
                let body = body_kg.max(total).max(1.0);
                let filled = (total / body).sqrt() as f32 * bh;
                let mut y = r.max.y;
                let mut spans = [(0.0f32, 0.0f32); 6];
                for (i, kg) in matter.iter().enumerate() {
                    let h = (*kg / total.max(1.0)) as f32 * filled;
                    let top = (y - h).max(r.min.y);
                    if h > 0.0 {
                        p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.min.x, top), egui::pos2(r.max.x, y)), 0.0, rgb(COLOURS[i]));
                    }
                    spans[i] = (top, y);
                    y = top;
                }
                // (Ticks at a tenth, a quarter and half of the body, so the bar reads as a share of it.)
                for q in [0.1f32, 0.25, 0.5] {
                    let ty = r.max.y - bh * q.sqrt();
                    p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.max.x - 3.0, ty), egui::pos2(r.max.x, ty + 1.0)), 0.0, DIM);
                }
                let at = resp.hover_pos();
                let resp = resp.on_hover_ui_at_pointer(|ui| {
                    let hit = at.and_then(|q| spans.iter().position(|&(t, b)| q.y >= t && q.y <= b && b > t));
                    match hit {
                        Some(i) => {
                            ui.label(egui::RichText::new(format!("{}  {}", NAMES[i], mass(matter[i]))).color(rgb(COLOURS[i])).strong());
                            ui.label(egui::RichText::new(format!("{:.0}% OF THE SWARM'S MATTER", 100.0 * matter[i] / total.max(1.0))).color(DIM));
                        }
                        None => {
                            ui.label(egui::RichText::new(format!("THE BODY  {}", mass(body_kg))).strong());
                            ui.label(egui::RichText::new(format!("{:.0}% EATEN", consumed * 100.0)).color(DIM));
                        }
                    }
                    ui.separator();
                    for i in (0..6).rev() {
                        if matter[i] > 0.0 {
                            ui.label(egui::RichText::new(format!("{:<14} {}", NAMES[i], mass(matter[i]))).color(if hit == Some(i) { rgb(COLOURS[i]) } else { DIM }));
                        }
                    }
                    ui.label(egui::RichText::new("CLICK  THE FULL STOCKPILE").color(DIM).size(px * 0.8));
                });
                open_matter = resp.clicked();
                ui.vertical(|ui| {
                    ui.label(egui::RichText::new("MATTER").color(DIM).size(px * 0.8));
                    ui.label(egui::RichText::new(mass(total)).size(px * 1.3));
                    ui.label(egui::RichText::new(format!("OF {}", mass(body_kg))).color(DIM).size(px * 0.8));
                });
                ui.add_space(px * 0.8);
                // ENERGY: the bar, balance at its middle, surplus up, deficit down; the reserve at
                // its edge.
                let (r, resp) = ui.allocate_exact_size(egui::vec2(bw, bh), egui::Sense::click());
                let p = ui.painter();
                p.rect_filled(r, 0.0, egui::Color32::from_rgb(22, 22, 26));
                let mid = r.center().y;
                let f = (hud.net / hud.flow.max(1e-6)).clamp(-1.0, 1.0) as f32;
                let h = f.abs() * bh * 0.5;
                if h >= 1.0 {
                    let (top, bot, col) = if f > 0.0 { (mid - h, mid, SURPLUS) } else { (mid, mid + h, DEFICIT) };
                    p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.min.x, top), egui::pos2(r.max.x - 4.0, bot)), 0.0, col);
                }
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.min.x - 2.0, mid - 1.0), egui::pos2(r.max.x + 2.0, mid + 1.0)), 0.0, egui::Color32::from_rgb(220, 220, 214));
                let cap = grid.as_ref().map_or(1.0, |g| g.cap).max(1.0);
                let s = (reserve / cap).clamp(0.0, 1.0) as f32;
                p.rect_filled(egui::Rect::from_min_max(egui::pos2(r.max.x - 3.0, r.max.y - s * bh), egui::pos2(r.max.x, r.max.y)), 0.0, RESERVE);
                let at = resp.hover_pos();
                let resp = resp.on_hover_ui_at_pointer(|ui| {
                    let Some(g) = &grid else {
                        ui.label("NO ENERGY BOOKS");
                        return;
                    };
                    let up = at.is_some_and(|q| q.y < mid);
                    if up {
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
                    ui.label(egui::RichText::new("CLICK  THE FULL BOOKS").color(DIM).size(px * 0.8));
                });
                open_energy = resp.clicked();
                let lr = ui.vertical(|ui| {
                    ui.label(egui::RichText::new("ENERGY").color(DIM).size(px * 0.8));
                    ui.label(egui::RichText::new(crate::power::energy(reserve)).size(px * 1.3));
                    ui.label(egui::RichText::new(crate::power::power(hud.net, true)).color(if hud.net >= 0.0 { SURPLUS } else { DEFICIT }).size(px * 0.8));
                });
                if let Some(g) = &grid {
                    lr.response.on_hover_ui(|ui| {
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
            });
        });
    });
    if open_matter {
        hud.matter = !hud.matter;
    }
    if open_energy {
        hud.energy = !hud.energy;
    }
    Ok(())
}
