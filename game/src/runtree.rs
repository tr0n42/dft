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

fn run_tree(mut contexts: EguiContexts, run: Option<Res<Run>>, mut page: ResMut<crate::treepage::TreePage>, body: Res<crate::Body>, mut written: Local<Option<(u64, u64)>>, mut master: Local<Option<dft_sim::master::Master>>) -> Result {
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
    let title = match &prize {
        Some(p) if p.harvested_at.is_none() => format!("RUN TREE   {} {:.0}%", p.name.to_uppercase(), pct(p)),
        Some(p) => format!("RUN TREE   {} TAKEN", p.name.to_uppercase()),
        None => "RUN TREE".to_string(),
    };
    let total_w: f64 = branches.iter().map(|b| b.weight).sum::<f64>().max(1e-9);
    egui::Window::new(title)
        .id(egui::Id::new("run-tree-window"))
        .default_open(true)
        .collapsible(true)
        .resizable(false)
        .anchor(egui::Align2::LEFT_BOTTOM, [10.0, -10.0])
        .show(ctx, |ui| {
            if let Some(p) = &prize {
                ui.label(format!("{}  {:.1} KT  VALUE {:.1}  {}/{}", p.name.to_uppercase(), p.mass_kg / 1e6, p.value, p.total - p.left, p.total));
                ui.separator();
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
    // broken down, and gone; the haul then added to the master swarm (src/master.rs), once.
    if let Some(p) = &prize
        && let Some(h) = p.harvested_at
    {
        let seed = body.0.spec.seed;
        if exit.phase >= 4 && written.as_ref().is_none_or(|w| *w != (seed, exit.haul_kg.to_bits())) {
            *written = Some((seed, exit.haul_kg.to_bits()));
            let rec = dft_sim::master::RunRecord {
                body: body.0.spec.name.clone(),
                seed,
                haul_kg: exit.haul_kg,
                core: p.name.clone(),
                core_value: p.value,
                game_s: t,
                energy_lost: exit.energy_lost,
                ended: std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0),
            };
            match dft_sim::master::Master::add(&crate::saves::save_dir().join("master-swarm.toml"), rec) {
                Ok(m) => *master = Some(m),
                Err(e) => eprintln!("master swarm: {e}"),
            }
        }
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
            .anchor(egui::Align2::CENTER_TOP, [0.0, 70.0])
            .show(ctx, |ui| {
                ui.label(format!("{}  {}  {:.1} KT  VALUE {:.1}", p.name.to_uppercase(), mins(h), p.mass_kg / 1e6, p.value));
                match exit.phase {
                    0 | 1 => {
                        ui.label(format!("RECALL  {:.0} T IN", exit.recovered_kg / 1000.0));
                    }
                    2 => {
                        ui.label(format!("SHIPS LEFT  {ships}"));
                    }
                    3 => {
                        ui.label(format!("ABOARD  {:.0} T", delivered / 1000.0));
                    }
                    _ => {
                        ui.label(format!("{}  HAUL {:.0} T  ENERGY LOST {:.0} E", mins(t), exit.haul_kg / 1000.0, exit.energy_lost));
                        if let Some(m) = master.as_ref() {
                            ui.label(format!("MASTER SWARM  {:.0} T  RUNS {}  CORES {:.1}", m.mass_kg / 1000.0, m.run.len(), m.core_value));
                        }
                    }
                }
                let done: usize = branches.iter().map(|b| b.done).sum();
                ui.label(egui::RichText::new(format!("UPGRADES  {done}")).weak());
            });
    }
    Ok(())
}
