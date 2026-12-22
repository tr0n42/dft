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

fn run_tree(mut contexts: EguiContexts, run: Option<Res<Run>>) -> Result {
    let Some(run) = run else { return Ok(()) };
    let ctx = contexts.ctx_mut()?;
    let (branches, prize, t, delivered) = {
        let out = run.0.out.lock();
        (out.stats.research.clone(), out.stats.prize.clone(), out.stats.time, out.stats.mass)
    };
    if branches.is_empty() && prize.is_none() {
        return Ok(());
    }
    let title = match &prize {
        Some(p) if p.harvested_at.is_none() => format!("Run tree  ·  {} {:.0}% cut", p.name, 100.0 * (1.0 - p.left as f64 / p.total.max(1) as f64)),
        Some(p) => format!("Run tree  ·  {} harvested", p.name),
        None => "Run tree".to_string(),
    };
    egui::Window::new(title)
        .id(egui::Id::new("run-tree-window"))
        .default_open(true)
        .collapsible(true)
        .resizable(false)
        .anchor(egui::Align2::LEFT_BOTTOM, [10.0, -10.0])
        .show(ctx, |ui| {
            if let Some(p) = &prize {
                ui.label(format!("{}: {:.1} kt at the middle, worth {:.1}. {} of {} cells left.", p.name, p.mass_kg / 1e6, p.value, p.left, p.total));
                ui.separator();
            }
            if branches.is_empty() {
                return;
            }
            ui.label(egui::RichText::new("Weights: where research goes. That is the only choice.").weak());
            let mut changed = false;
            let mut w: Vec<f64> = branches.iter().map(|b| b.weight).collect();
            egui::Grid::new("run-tree-grid").num_columns(4).spacing([10.0, 4.0]).show(ui, |ui| {
                for (i, b) in branches.iter().enumerate() {
                    ui.label(egui::RichText::new(format!("{}  {}/{}", b.name, b.done, b.total)).strong());
                    if ui.add(egui::Slider::new(&mut w[i], 0.0..=4.0).step_by(0.5).show_value(true)).changed() {
                        changed = true;
                    }
                    ui.label(egui::RichText::new(format!("{:>3.0}%", b.share * 100.0)).monospace());
                    match &b.next {
                        Some((name, does, pk, pe)) => {
                            let paid = pk.min(*pe) as f32;
                            ui.add(egui::ProgressBar::new(paid).desired_width(140.0).text(format!("{name}: {does}")));
                        }
                        None => {
                            ui.label("all done");
                        }
                    }
                    ui.end_row();
                }
            });
            if changed {
                let mut a = [0.0; 8];
                for (i, v) in w.iter().enumerate().take(8) {
                    a[i] = *v;
                }
                run.0.control.lock().weights = Some((a, w.len().min(8)));
            }
        });
    // The run's end: the core harvested.
    if let Some(p) = &prize
        && let Some(h) = p.harvested_at
    {
        egui::Window::new(format!("The {} is harvested", p.name.to_lowercase()))
            .id(egui::Id::new("core-harvested"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, -120.0])
            .show(ctx, |ui| {
                ui.label(format!("Cut out at {}: {:.1} kt, worth {:.1} to the master swarm.", mins(h), p.mass_kg / 1e6, p.value));
                ui.label(format!("The swarm launches with {:.0} t aboard.", delivered / 1000.0));
                let done: usize = branches.iter().map(|b| b.done).sum();
                ui.label(format!("Research done: {done} upgrades ({}).", branches.iter().map(|b| format!("{} {}", b.name, b.done)).collect::<Vec<_>>().join(", ")));
                let _ = t;
            });
    }
    Ok(())
}
