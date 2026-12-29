//! The run tree panel (Benjamin, 22 Dec 2026: "your only viable choices in game are the weight
//! you apply to upgrades"): each branch of the run tree (dft-sim units/research.rs) with a
//! slider for its weight, the share of research that gives it, its next upgrade and how far it
//! is paid; the core, the run's prize (units/prize.rs), and when it is harvested, the run's end.
use crate::Run;
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};

pub struct RunTreePlugin;

impl Plugin for RunTreePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(EguiPrimaryContextPass, run_tree);
    }
}

fn mins(s: f64) -> String {
    format!("{}:{:02}", (s / 60.0) as u64, (s % 60.0) as u64)
}

fn run_tree(mut contexts: EguiContexts, run: Option<Res<Run>>, mut page: ResMut<crate::treepage::TreePage>) -> Result {
    // (Not over the campaign's screens: campaign.rs.)
    if crate::campaign::covering() {
        return Ok(());
    }
    let Some(run) = run else { return Ok(()) };
    let ctx = contexts.ctx_mut()?;
    let (branches, prize, t, delivered, exit, ships) = {
        let out = run.0.out.lock();
        (out.stats.research.clone(), out.stats.prize.clone(), out.stats.time, out.stats.mass, out.stats.exit.clone(), out.stats.cargo_caps.len() + out.stats.store.ships.len())
    };
    if branches.is_empty() && prize.is_none() {
        return Ok(());
    }
    // (Short lines in the game's own voice, its own font: blockfont.rs. Benjamin, 22 Dec: "I don't
    // want it to look like AI wrote this.")
    let pct = |p: &dft_sim::swarm::PrizeView| 100.0 * (1.0 - p.left as f64 / p.total.max(1) as f64);
    // (No run tree yet, the small start: the core alone.)
    let head = if branches.is_empty() { "" } else { "RUN TREE   " };
    let title = match &prize {
        Some(p) if p.harvested_at.is_none() => format!("{head}{} {:.0}%", p.name.to_uppercase(), pct(p)),
        Some(p) => format!("{head}{} TAKEN", p.name.to_uppercase()),
        None => "RUN TREE".to_string(),
    };
    let total_w: f64 = branches.iter().map(|b| b.weight).sum::<f64>().max(1e-9);
    egui::Window::new(title)
        .id(egui::Id::new("run-tree-window"))
        .default_open(true)
        .collapsible(true)
        .resizable(false)
        .anchor(egui::Align2::LEFT_BOTTOM, [crate::dev::MARGIN, -crate::dev::MARGIN])
        .show(ctx, |ui| {
            if let Some(p) = &prize {
                ui.label(format!("{}  VALUE {:.1}  {}/{} CELLS", mass(p.mass_kg), p.value, p.total - p.left, p.total));
                if !branches.is_empty() {
                    ui.separator();
                }
            }
            if branches.is_empty() {
                return;
            }
            let b = ui.button("UPGRADE TREE  [TAB]");
            if b.clicked() {
                page.open = true;
                // (Its focus let go: a focused button made egui take the Tab.)
                b.surrender_focus();
            }
            egui::Grid::new("run-tree-grid").num_columns(3).spacing([12.0, 4.0]).show(ui, |ui| {
                for b in &branches {
                    ui.label(format!("{} {}/{}", b.name.to_uppercase(), b.done, b.total));
                    ui.add(egui::ProgressBar::new((b.weight / total_w) as f32).desired_width(90.0).text(format!("{:.0}%", b.weight / total_w * 100.0)));
                    match &b.next {
                        Some((name, _, pk, pe)) => {
                            ui.add(egui::ProgressBar::new(pk.min(*pe) as f32).desired_width(170.0).text(name.to_uppercase()));
                        }
                        None => {
                            ui.label("-");
                        }
                    }
                    ui.end_row();
                }
            });
        });
    // The run's end (dft-sim units/exit.rs): the core harvested, the swarm called home, its ships
    // broken down, and gone. (The master swarm's book takes the run then: campaign.rs.)
    if let Some(p) = &prize
        && let Some(h) = p.harvested_at
    {
        let title = match exit.phase {
            0 | 1 => format!("{} TAKEN", p.name.to_uppercase()),
            2 => "BREAKDOWN".to_string(),
            3 => "DEPARTURE".to_string(),
            _ => "GONE".to_string(),
        };
        egui::Window::new(title)
            .id(egui::Id::new("core-harvested"))
            .collapsible(false)
            .resizable(false)
            // (Top right, under the swarm's readouts: at the top centre it hid the swarm's arc as it
            // left; cinematic critic, 23 Dec.)
            .anchor(egui::Align2::RIGHT_TOP, [-crate::dev::MARGIN, crate::hud::below(ctx)])
            .show(ctx, |ui| {
                ui.label(format!("{}  {}  {}  VALUE {:.1}", p.name.to_uppercase(), mins(h), mass(p.mass_kg), p.value));
                match exit.phase {
                    0 | 1 => {
                        ui.label(format!("RECALL  {} IN", mass(exit.recovered_kg)));
                    }
                    2 => {
                        // (Counting up what the swarm takes back, not down the ships: the last thing
                        // seen is the swarm eating; game-flow critic, 23 Dec.)
                        ui.label(format!("TAKEN BACK  {}", mass(exit.recovered_kg)));
                        ui.label(egui::RichText::new(format!("SHIPS  {ships}")).weak());
                    }
                    3 => {
                        ui.label(format!("ABOARD  {}", mass(delivered)));
                    }
                    _ => {
                        ui.label(format!("{}  HAUL {}  ENERGY LOST {}", mins(t), mass(exit.haul_kg), crate::power::energy(exit.energy_lost)));
                    }
                }
                let done: usize = branches.iter().map(|b| b.done).sum();
                ui.label(egui::RichText::new(format!("UPGRADES  {done}")).weak());
            });
    }
    Ok(())
}

/// A mass for the end card, in the unit that keeps it short: 302 T, 4.3 KT, 1.83 MT.
fn mass(kg: f64) -> String {
    let t = kg / 1000.0;
    if t >= 1e6 { format!("{:.2} MT", t / 1e6) }
    else if t >= 1e4 { format!("{:.0} KT", t / 1e3) }
    else if t >= 1e3 { format!("{:.1} KT", t / 1e3) }
    else { format!("{t:.0} T") }
}
