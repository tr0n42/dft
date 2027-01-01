//! The home base's pages, one a work (home.rs), in the upgrade tree page's look: black, the game's
//! block font, terse lines (Benjamin, 23 Dec 2026: "we can click on various buildings and choose
//! to explore game statistics, mass totals, meta upgrades, permanant upgrades, and choose our next
//! target"):
//! - SURVEY ARRAY: three bodies, each a cut-away slice from its own cells at the survey's
//!   resolution (unknown cells dark), its distance, size, the time estimate as a block bar (solid
//!   where sure, dithered at its ends), its uncommon elements as a drill core, the core once the
//!   survey can tell, and a grade stamped in heat colours (the art director's C1-C5);
//! - ARCHIVE: the statistics (dft-sim src/master.rs `stats`) and the runs;
//! - HOARD: every material held, as nodes of the matter itself round the hoard, by class, with the
//!   elements and the cores in the vault;
//! - FORGE: the master swarm's first upgrades, and the meta tree's sealed places;
//! - WHEEL: the lottery, still to come.
use crate::campaign::{Campaign, Page};
use crate::home::HomeArt;
use bevy_egui::egui::{self, Color32, Pos2, Rect, pos2, vec2};
use dft_sim::master::Target;

pub(crate) const INK: Color32 = Color32::from_rgb(214, 206, 188);
pub(crate) const DIM: Color32 = Color32::from_rgb(130, 124, 114);
pub(crate) const FAINT: Color32 = Color32::from_rgb(70, 68, 64);
pub(crate) const WARN: Color32 = Color32::from_rgb(220, 140, 90);
pub(crate) const SHADOW: Color32 = Color32::from_rgb(8, 8, 10);

pub(crate) fn c32(c: [f32; 3]) -> Color32 {
    Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8)
}

pub(crate) fn c8(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// The grade's colour, by heat from cold iron to white (the art director's C4r: no blue or
/// purple, no loot rainbow): F FIRE 6, D 5, C 4, B 3, A 2, S 1, S+ and S++ 0.
pub(crate) fn grade_colour(g: &str) -> Color32 {
    let fire = crate::energy_art::FIRE.0;
    let step = match g {
        "F" => 6,
        "D" => 5,
        "C" => 4,
        "B" => 3,
        "A" => 2,
        "S" => 1,
        _ => 0,
    };
    c32(fire[step.min(fire.len() - 1)])
}

pub(crate) fn mins(s: f64) -> String {
    format!("{:.0}", s / 60.0)
}

/// The page's frame: black, its title, the way back. Returns the content's rect and the block size.
pub(crate) fn frame(ui: &mut egui::Ui, screen: Rect, title: &str, sub: &str) -> (Rect, f32) {
    let painter = ui.painter();
    painter.rect_filled(screen, 0.0, Color32::from_rgb(4, 4, 6));
    let bpx = (screen.height() / 270.0).round().max(2.0);
    crate::blockfont::text(painter, pos2(screen.min.x + 8.0 * bpx, screen.min.y + 8.0 * bpx), egui::Align2::LEFT_TOP, title, bpx * 2.0, INK, Some(SHADOW));
    if !sub.is_empty() {
        crate::blockfont::text(painter, pos2(screen.min.x + 8.0 * bpx, screen.min.y + 26.0 * bpx), egui::Align2::LEFT_TOP, sub, bpx, DIM, None);
    }
    crate::blockfont::text(painter, pos2(screen.max.x - 8.0 * bpx, screen.min.y + 8.0 * bpx), egui::Align2::RIGHT_TOP, "ESC  BACK", bpx, DIM, None);
    (Rect::from_min_max(pos2(screen.min.x + 8.0 * bpx, screen.min.y + 40.0 * bpx), pos2(screen.max.x - 8.0 * bpx, screen.max.y - 8.0 * bpx)), bpx)
}

/// A button drawn in blocks: its rect, its words; whether it was clicked.
pub(crate) fn block_button(ui: &mut egui::Ui, r: Rect, s: &str, bpx: f32, on: bool) -> bool {
    let resp = ui.allocate_rect(r, if on { egui::Sense::click() } else { egui::Sense::hover() });
    let painter = ui.painter();
    let lit = on && resp.hovered();
    painter.rect_filled(r, 0.0, if lit { Color32::from_rgb(66, 58, 40) } else if on { Color32::from_rgb(40, 36, 30) } else { Color32::from_rgb(20, 20, 22) });
    painter.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), bpx)), 0.0, if on { Color32::from_rgb(110, 96, 64) } else { FAINT });
    crate::blockfont::text(painter, r.center(), egui::Align2::CENTER_CENTER, s, bpx, if on { INK } else { FAINT }, None);
    on && resp.clicked()
}

/// The page open now. Returns a target when the starter swarm is to be sent.
pub fn page(ctx: &egui::Context, c: &mut Campaign, art: &mut HomeArt, now: f64) -> Option<Target> {
    let screen = ctx.content_rect();
    let mut out = None;
    if c.thumbs_stale {
        art.thumbs.clear();
        c.thumbs_stale = false;
    }
    egui::Area::new(egui::Id::new("home-page")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        ui.allocate_rect(screen, egui::Sense::click_and_drag());
        match c.page {
            Page::Survey => out = crate::starmap::page(ui, screen, c, art, now),
            Page::Archive => archive(ui, screen, c),
            Page::Hoard => hoard(ui, screen, c, art),
            Page::Forge => crate::ideas::page(ui, screen, c, art, now),
            Page::Wheel => wheel(ui, screen, c),
            Page::City => {}
        }
        if let Some(msg) = &c.msg {
            let bpx = (screen.height() / 270.0).round().max(2.0);
            crate::blockfont::text(ui.painter(), pos2(screen.center().x, screen.max.y - 6.0 * bpx), egui::Align2::CENTER_BOTTOM, msg, bpx, WARN, None);
        }
    });
    out
}

fn archive(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign) {
    let (area, bpx) = frame(ui, screen, "ARCHIVE", &format!("{} EXPEDITIONS", c.master.run.len()));
    let painter = ui.painter();
    let stats = c.master.stats();
    let cols = 3;
    let col_w = area.width() / cols as f32;
    let mut y = [area.min.y; 3];
    for (i, (head, rows)) in stats.iter().enumerate() {
        let k = (0..cols).min_by(|&a, &b| y[a].total_cmp(&y[b])).unwrap_or(i % cols);
        let x = area.min.x + col_w * k as f32;
        crate::blockfont::text(painter, pos2(x, y[k]), egui::Align2::LEFT_TOP, head, bpx * 1.5, INK, Some(SHADOW));
        y[k] += 14.0 * bpx;
        for (label, v) in rows {
            crate::blockfont::text(painter, pos2(x, y[k]), egui::Align2::LEFT_TOP, label, bpx, DIM, None);
            crate::blockfont::text(painter, pos2(x + col_w - 12.0 * bpx, y[k]), egui::Align2::RIGHT_TOP, v, bpx, INK, None);
            y[k] += 10.0 * bpx;
        }
        y[k] += 8.0 * bpx;
    }
    // The runs, newest first.
    let mut yy = y.iter().cloned().fold(0.0, f32::max) + 4.0 * bpx;
    if yy < area.max.y - 30.0 * bpx {
        crate::blockfont::text(painter, pos2(area.min.x, yy), egui::Align2::LEFT_TOP, "MEALS", bpx * 1.5, INK, Some(SHADOW));
        yy += 14.0 * bpx;
        for r in c.master.run.iter().rev() {
            if yy > area.max.y - 10.0 * bpx {
                break;
            }
            let rep = &r.report;
            let (yr, d, _) = c.master.date_at(r.day_home);
            let line = format!(
                "{yr}.{d:03}  {:<20} {:<14} {:>4} MIN  {:<12} HOME {}  GRADE {}",
                rep.body.to_uppercase(),
                if r.kind.is_empty() { "FIRST MEAL".into() } else { r.kind.to_uppercase() },
                mins(rep.core_s),
                rep.core.to_uppercase(),
                crate::travel::mass(r.home_kg),
                if r.grade.is_empty() { "-" } else { &r.grade }
            );
            crate::blockfont::text(painter, pos2(area.min.x, yy), egui::Align2::LEFT_TOP, &line, bpx, DIM, None);
            yy += 10.0 * bpx;
        }
    }
}

/// The elements in order of atomic number (for their place in the periodic table).
const SYMBOLS: [&str; 118] = [
    "H", "He", "Li", "Be", "B", "C", "N", "O", "F", "Ne", "Na", "Mg", "Al", "Si", "P", "S", "Cl", "Ar", "K", "Ca", "Sc", "Ti", "V", "Cr", "Mn", "Fe", "Co", "Ni", "Cu", "Zn", "Ga", "Ge", "As", "Se", "Br", "Kr", "Rb", "Sr", "Y", "Zr", "Nb", "Mo", "Tc", "Ru", "Rh", "Pd", "Ag", "Cd", "In", "Sn", "Sb", "Te", "I", "Xe", "Cs", "Ba", "La", "Ce", "Pr", "Nd", "Pm", "Sm", "Eu", "Gd", "Tb", "Dy", "Ho", "Er", "Tm", "Yb", "Lu", "Hf", "Ta", "W", "Re", "Os", "Ir", "Pt", "Au", "Hg", "Tl", "Pb", "Bi", "Po", "At", "Rn", "Fr", "Ra", "Ac", "Th", "Pa", "U", "Np", "Pu", "Am", "Cm", "Bk", "Cf", "Es", "Fm", "Md", "No", "Lr", "Rf", "Db", "Sg", "Bh", "Hs", "Mt", "Ds", "Rg", "Cn", "Nh", "Fl", "Mc", "Lv", "Ts", "Og",
];

/// An element's place in the periodic table (column 0-17, row 0-9: the lanthanides and actinides
/// in rows 8 and 9).
fn table_pos(z: usize) -> (usize, usize) {
    match z {
        1 => (0, 0),
        2 => (17, 0),
        3..=4 => (z - 3, 1),
        5..=10 => (z - 5 + 12, 1),
        11..=12 => (z - 11, 2),
        13..=18 => (z - 13 + 12, 2),
        19..=36 => (z - 19, 3),
        37..=54 => (z - 37, 4),
        55..=56 => (z - 55, 5),
        57..=71 => (z - 57 + 2, 8),
        72..=86 => (z - 72 + 3, 5),
        87..=88 => (z - 87, 6),
        89..=103 => (z - 89 + 2, 9),
        _ => (z - 104 + 3, 6),
    }
}

/// The Hoard: the codex of what the master swarm holds (Benjamin, 23 Dec: "much like the periodic
/// table and codex, documenting our total atomic material and our total unprocessed other
/// materials as well as parts returned from the swarm"): the periodic table of every element
/// gathered, the materials held still unprocessed, the machines and parts the swarm brought home.
fn hoard(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign, art: &mut HomeArt) {
    let m = c.master.clone();
    let atoms: f64 = m.elements.values().sum();
    let raw = m.mass_kg();
    let parts: u64 = m.parts.values().sum::<u64>() + m.units.values().sum::<u64>();
    let (area, bpx) = frame(ui, screen, "HOARD", &format!("ATOMIC {}   UNPROCESSED {}   PARTS {}   CORES {}", crate::travel::mass(atoms), crate::travel::mass(raw), parts, m.cores.len()));
    // Tabs (Benjamin, 23 Dec: "one page as a periodic table and then have another tab for a
    // material catalog").
    // (DFT_HOARD_TAB=n opens a tab at the start, for filming.)
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if let Some(t) = std::env::var("DFT_HOARD_TAB").ok().and_then(|v| v.parse::<u8>().ok()) {
            art.hoard_tab = t.min(2);
        }
    });
    let names = ["ELEMENTS", "MATERIALS", "BROUGHT HOME"];
    let mut x = area.min.x;
    let th = 14.0 * bpx;
    for (k, n) in names.iter().enumerate() {
        let w = crate::blockfont::measure(n, bpx).x + 16.0 * bpx;
        let r = Rect::from_min_size(pos2(x, area.min.y), vec2(w, th));
        if block_button(ui, r, n, bpx, true) && art.hoard_tab as usize != k {
            art.hoard_tab = k as u8;
            art.hoard_scroll = 0.0;
        }
        if art.hoard_tab as usize == k {
            ui.painter().rect_filled(Rect::from_min_size(pos2(r.min.x, r.max.y + bpx), vec2(r.width(), bpx)), 0.0, INK);
        }
        x += w + 6.0 * bpx;
    }
    let body = Rect::from_min_max(pos2(area.min.x, area.min.y + th + 8.0 * bpx), area.max);
    match art.hoard_tab {
        0 => elements_tab(ui, screen, body, bpx, &m),
        1 => materials_tab(ui, body, bpx, &m, art),
        _ => home_tab(ui, body, bpx, &m),
    }
}

/// The Hoard's elements: the periodic table, each element lit by the mass gathered.
fn elements_tab(ui: &mut egui::Ui, screen: Rect, area: Rect, bpx: f32, m: &dft_sim::master::Master) {
    let atoms: f64 = m.elements.values().sum();
    let painter = ui.painter().clone();
    let pointer = ui.ctx().pointer_hover_pos();
    let cell = (area.width() / 18.4).min(area.height() / 9.7).floor();
    let gap = (cell * 0.07).max(1.0);
    let t0 = pos2(area.min.x + (area.width() - cell * 18.0) / 2.0, area.min.y);
    let most = m.elements.values().cloned().fold(1.0, f64::max).log10();
    let mut hover: Option<(String, f64, usize, Pos2)> = None;
    let fire = crate::energy_art::FIRE.0;
    for (zi, sym) in SYMBOLS.iter().enumerate() {
        let z = zi + 1;
        let (col, row) = table_pos(z);
        let y = t0.y + if row >= 8 { (row as f32 - 0.6) * cell } else { row as f32 * cell };
        let r = Rect::from_min_size(pos2(t0.x + col as f32 * cell, y), vec2(cell - gap, cell - gap));
        let kg = m.elements.get(*sym).copied().unwrap_or(0.0);
        // (Lit by how much is held: cold iron for a trace, to white for the most, by log mass; the
        // whole ladder, not crushed: brightness is the amount, art critic 23 Dec.)
        let (bg, ink) = if kg > 0.0 {
            let u = ((kg.max(1.0).log10() / most.max(1.0)) as f32).clamp(0.0, 1.0);
            let k = (6.0 - u * 5.0).round() as usize;
            (c32(fire[k.min(6)]), if k <= 2 { Color32::from_rgb(20, 16, 14) } else { INK })
        } else {
            (Color32::from_rgb(16, 16, 18), FAINT)
        };
        painter.rect_filled(r, 0.0, bg);
        crate::blockfont::text(&painter, pos2(r.min.x + cell * 0.08, r.min.y + cell * 0.08), egui::Align2::LEFT_TOP, &z.to_string(), (cell / 34.0).max(0.6), if kg > 0.0 { ink } else { FAINT }, None);
        crate::blockfont::text(&painter, r.center() + vec2(0.0, -cell * 0.04), egui::Align2::CENTER_CENTER, sym, (cell / 14.0).max(1.0), ink, None);
        if kg > 0.0 {
            crate::blockfont::text(&painter, pos2(r.center().x, r.max.y - cell * 0.08), egui::Align2::CENTER_BOTTOM, &short_mass(kg), (cell / 30.0).max(0.6), ink, None);
        }
        if pointer.is_some_and(|p| r.contains(p)) {
            hover = Some((sym.to_string(), kg, z, r.right_top()));
            let t = (cell * 0.12).round().max(2.0);
            for (cx, cy) in [(r.min.x, r.min.y), (r.max.x - t, r.min.y), (r.min.x, r.max.y - t), (r.max.x - t, r.max.y - t)] {
                painter.rect_filled(Rect::from_min_size(pos2(cx, cy), vec2(t, t)), 0.0, INK);
            }
        }
    }
    // The key: the ladder from a trace to the most held.
    {
        let kx = t0.x + 3.0 * cell;
        let ky = t0.y + cell * 1.2;
        crate::blockfont::text(&painter, pos2(kx, ky), egui::Align2::LEFT_TOP, "TRACE", (cell / 28.0).max(0.6), DIM, None);
        let sw = cell * 0.55;
        for (i, k) in (1..=6).rev().enumerate() {
            painter.rect_filled(Rect::from_min_size(pos2(kx + i as f32 * sw, ky + cell * 0.32), vec2(sw - 1.0, sw)), 0.0, c32(fire[k]));
        }
        crate::blockfont::text(&painter, pos2(kx + 6.0 * sw, ky), egui::Align2::RIGHT_TOP, &format!("MOST {}", crate::travel::mass(10f64.powf(most))), (cell / 28.0).max(0.6), DIM, None);
        let found = m.elements.values().filter(|v| **v > 0.0).count();
        crate::blockfont::text(&painter, pos2(kx, ky + cell * 1.1), egui::Align2::LEFT_TOP, &format!("{found} OF 118 ELEMENTS GATHERED"), (cell / 26.0).max(0.6), INK, None);
    }
    if let Some((sym, kg, z, at)) = hover {
        let name = element_name(&sym);
        let share = if atoms > 0.0 { kg / atoms * 100.0 } else { 0.0 };
        let lines = [format!("{}  {}", name.to_uppercase(), z), format!("GATHERED {}", crate::travel::mass(kg)), format!("{share:.3}% OF ALL MATTER")];
        card(&painter, screen, at, cell, &lines, bpx);
    }
}

/// A hover card: its first line bright, the rest dim, kept on the screen.
fn card(painter: &egui::Painter, screen: Rect, at: Pos2, step: f32, lines: &[String], bpx: f32) {
    let w = lines.iter().map(|l| crate::blockfont::measure(l, bpx).x).fold(0.0, f32::max) + 12.0 * bpx;
    let h = 10.0 * bpx + lines.len() as f32 * 10.0 * bpx;
    let mut r = Rect::from_min_size(at + vec2(4.0, 0.0), vec2(w, h));
    if r.max.x > screen.max.x {
        r = r.translate(vec2(-(r.width() + step + 8.0), 0.0));
    }
    if r.max.y > screen.max.y {
        r = r.translate(vec2(0.0, screen.max.y - r.max.y - 4.0));
    }
    painter.rect_filled(r, 0.0, Color32::from_rgb(16, 15, 15));
    painter.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), bpx)), 0.0, DIM);
    for (i, l) in lines.iter().enumerate() {
        crate::blockfont::text(painter, pos2(r.min.x + 6.0 * bpx, r.min.y + 5.0 * bpx + i as f32 * 10.0 * bpx), egui::Align2::LEFT_TOP, l, bpx, if i == 0 { INK } else { DIM }, None);
    }
}

/// The Hoard's materials, after the run's own materials page (stockpile.rs): those found, with a
/// swatch grained like the ground, how much is held, and how they behave; then, darker, those a
/// body held that its run missed. Nothing yet undiscovered is shown, nor how many kinds there are
/// in all (Benjamin, 23 Dec: "don't show materials that haven't been discovered yet at all. don't
/// show a total number of materials in the universe either. We will make an upgrade for that later
/// as an endgame goal"). Hover one for what it is made of.
fn materials_tab(ui: &mut egui::Ui, area: Rect, bpx: f32, m: &dft_sim::master::Master, art: &mut HomeArt) {
    let screen = ui.ctx().content_rect();
    let pointer = ui.ctx().pointer_hover_pos();
    // (Gathered first, most first; the blanks after, in the table's order.)
    let rows: Vec<(String, [u8; 3], f64, u8, f64, String, Vec<(String, f64)>, Option<f64>, f64, f64)> = {
        let mats = art.mats();
        let mut v: Vec<_> = (0..mats.len() as u16)
            .filter(|&id| id != dft_sim::materials::VACUUM)
            .map(|id| {
                let mt = mats.get(id);
                let mut cmp: Vec<(String, f64)> = mt.composition.iter().map(|(k, v)| (k.clone(), *v)).collect();
                cmp.sort_by(|a, b| b.1.total_cmp(&a.1));
                let got = m.gathered.get(&mt.name).copied().unwrap_or(0.0).max(m.hold.get(&mt.name).copied().unwrap_or(0.0));
                let held = m.hold.get(&mt.name).copied().unwrap_or(0.0);
                (mt.name.clone(), mt.colour, mt.multiplier, mt.hardness, mt.density, format!("{:?}", mt.state).to_uppercase(), cmp, mt.melts_at_k, got, held)
            })
            // (Found, or missed in some round; the undiscovered not at all.)
            .filter(|r| r.8 >= 1.0 || m.missed.contains_key(&r.0))
            .collect();
        v.sort_by(|a, b| (b.8 >= 1.0).cmp(&(a.8 >= 1.0)).then(b.8.total_cmp(&a.8)).then(a.0.cmp(&b.0)));
        v
    };
    let found = rows.iter().filter(|r| r.8 >= 1.0).count();
    let missed = rows.len() - found;
    let painter = ui.painter().clone();
    let head = if missed > 0 { format!("{found} KINDS OF MATTER FOUND   {missed} MISSED") } else { format!("{found} KINDS OF MATTER FOUND") };
    crate::blockfont::text(&painter, area.min, egui::Align2::LEFT_TOP, &head, bpx * 1.1, INK, None);
    let grid = Rect::from_min_max(pos2(area.min.x, area.min.y + 14.0 * bpx), area.max);
    let cols = ((grid.width() / (110.0 * bpx)).floor() as usize).clamp(3, 7);
    let gapx = 4.0 * bpx;
    let cw = (grid.width() - gapx * (cols as f32 - 1.0)) / cols as f32;
    let ch = 30.0 * bpx;
    let total_h = rows.len().div_ceil(cols) as f32 * (ch + gapx);
    // Its own scroll, by the wheel over it.
    if pointer.is_some_and(|p| grid.contains(p)) {
        art.hoard_scroll -= ui.ctx().input(|i| i.smooth_scroll_delta.y);
    }
    art.hoard_scroll = art.hoard_scroll.clamp(0.0, (total_h - grid.height()).max(0.0));
    let clip = painter.with_clip_rect(grid);
    let mut hovered = None;
    for (n, row) in rows.iter().enumerate() {
        let (col, rw) = (n % cols, n / cols);
        let r = Rect::from_min_size(pos2(grid.min.x + col as f32 * (cw + gapx), grid.min.y + rw as f32 * (ch + gapx) - art.hoard_scroll), vec2(cw, ch));
        if r.max.y < grid.min.y || r.min.y > grid.max.y {
            continue;
        }
        let known = row.8 >= 1.0;
        let over = pointer.is_some_and(|p| r.contains(p) && grid.contains(p));
        clip.rect_filled(r, 0.0, match (over, known) {
            (true, _) => Color32::from_rgb(36, 34, 33),
            (false, true) => Color32::from_rgb(22, 21, 21),
            (false, false) => Color32::from_rgb(13, 13, 13),
        });
        // Its swatch: a block of its cells, grained as the ground.
        let sw = (ch - 8.0 * bpx).floor();
        let cs = (sw / 5.0).floor();
        for j in 0..5 {
            for i in 0..5 {
                let g = 0.8 + 0.35 * unit_hash(n as u64 * 31 + j * 5 + i) as f32;
                // (A missed one darker: seen on its body, never brought home.)
                let c = row.1.map(|v| (v as f32 * g * if known { 1.0 } else { 0.4 }).min(255.0) as u8);
                clip.rect_filled(Rect::from_min_size(r.min + vec2(4.0 * bpx + i as f32 * cs, 4.0 * bpx + j as f32 * cs), vec2(cs, cs)), 0.0, c8(c));
            }
        }
        let tx = r.min.x + 8.0 * bpx + cs * 5.0;
        let name = row.0.to_uppercase();
        let mut nm = name.clone();
        while nm.len() > 3 && crate::blockfont::measure(&nm, bpx).x > r.max.x - tx - 3.0 * bpx {
            nm.pop();
        }
        crate::blockfont::text(&clip, pos2(tx, r.min.y + 4.0 * bpx), egui::Align2::LEFT_TOP, &nm, bpx, if known { INK } else { DIM }, None);
        if known {
            crate::blockfont::text(&clip, pos2(tx, r.min.y + 13.5 * bpx), egui::Align2::LEFT_TOP, &format!("HELD {}", crate::travel::mass(row.9)), bpx * 0.8, DIM, None);
            crate::blockfont::text(&clip, pos2(tx, r.min.y + 21.0 * bpx), egui::Align2::LEFT_TOP, &format!("X{:.2}  HARD {}", row.2, row.3), bpx * 0.75, FAINT, None);
        } else {
            let n = m.missed.get(&row.0).copied().unwrap_or(1);
            crate::blockfont::text(&clip, pos2(tx, r.min.y + 13.5 * bpx), egui::Align2::LEFT_TOP, &if n == 1 { "MISSED".to_string() } else { format!("MISSED {n} TIMES") }, bpx * 0.8, FAINT, None);
        }
        if over {
            hovered = Some((n, r.right_top()));
        }
    }
    // The scroll's place, in blocks at the right edge.
    if total_h > grid.height() {
        let k = grid.height() / total_h;
        let bar = Rect::from_min_size(pos2(grid.max.x + 3.0 * bpx, grid.min.y + art.hoard_scroll * k), vec2(1.5 * bpx, grid.height() * k));
        painter.rect_filled(bar, 0.0, FAINT);
    }
    if let Some((n, at)) = hovered {
        let row = &rows[n];
        let status = if row.8 >= 1.0 {
            format!("GATHERED {}   HELD {}", crate::travel::mass(row.8), crate::travel::mass(row.9))
        } else {
            let n = m.missed.get(&row.0).copied().unwrap_or(1);
            format!("ON A BODY, LEFT BEHIND {}", if n == 1 { "ONCE".to_string() } else { format!("{n} TIMES") })
        };
        let mut lines = vec![format!("{}  {}", row.0.to_uppercase(), row.5), status];
        let main: Vec<String> = row.6.iter().filter(|(_, f)| *f >= 0.001).map(|(e, f)| format!("{} {:.1}%", e.to_uppercase(), f * 100.0)).collect();
        for chunk in main.chunks(4) {
            lines.push(chunk.join("  "));
        }
        let tr = row.6.iter().filter(|(_, f)| *f < 0.001).count();
        if tr > 0 {
            lines.push(format!("AND TRACES OF {tr} MORE"));
        }
        lines.push(format!("{:.0} KG/M3   WORTH X{:.2}   HARDNESS {} OF 10", row.4, row.2, row.3));
        if let Some(k) = row.7 {
            lines.push(format!("MELTS AT {k:.0} K"));
        }
        card(&painter, screen, at, 0.0, &lines, bpx);
    }
}

/// A mass in a few characters (no decimals from 100 up): for the table's cells.
fn short_mass(kg: f64) -> String {
    let s = crate::travel::mass(kg);
    match s.split_once(' ') {
        Some((n, u)) => match n.parse::<f64>() {
            Ok(v) if v >= 100.0 => format!("{v:.0} {u}"),
            _ => s,
        },
        None => s,
    }
}

fn unit_hash(k: u64) -> f64 {
    dft_sim::noise::unit(dft_sim::noise::hash(0x5EED, k as i64, 0, 7))
}

/// The Hoard's machines and parts brought home to break down.
fn home_tab(ui: &mut egui::Ui, area: Rect, bpx: f32, m: &dft_sim::master::Master) {
    let painter = ui.painter().clone();
    let left = Rect::from_min_max(area.min, pos2(area.center().x - 10.0 * bpx, area.max.y));
    let right = Rect::from_min_max(pos2(area.center().x + 10.0 * bpx, area.min.y), area.max);
    crate::blockfont::text(&painter, left.min, egui::Align2::LEFT_TOP, "MACHINES", bpx * 1.3, INK, Some(SHADOW));
    crate::blockfont::text(&painter, right.min, egui::Align2::LEFT_TOP, "PARTS", bpx * 1.3, INK, Some(SHADOW));
    let row_h = 11.0 * bpx;
    let list = |rect: Rect, items: Vec<(String, u64)>| {
        let mut yy = rect.min.y + 16.0 * bpx;
        if items.is_empty() {
            crate::blockfont::text(&painter, pos2(rect.min.x, yy), egui::Align2::LEFT_TOP, "NOTHING YET: THE NEXT EXIT BRINGS THEM HOME", bpx, FAINT, None);
        }
        for (name, n) in items {
            if yy + row_h > rect.max.y {
                break;
            }
            crate::blockfont::text(&painter, pos2(rect.min.x, yy), egui::Align2::LEFT_TOP, &name.to_uppercase(), bpx, INK, None);
            crate::blockfont::text(&painter, pos2(rect.max.x, yy), egui::Align2::RIGHT_TOP, &num(n), bpx, INK, None);
            yy += row_h;
        }
    };
    let mut units: Vec<(String, u64)> = m.units.iter().map(|(k, n)| (k.clone(), *n)).collect();
    units.sort_by(|a, b| b.1.cmp(&a.1));
    let mut parts: Vec<(String, u64)> = m.parts.iter().map(|(k, n)| (k.clone(), *n)).collect();
    parts.sort_by(|a, b| b.1.cmp(&a.1));
    list(left, units);
    list(right, parts);
}

fn num(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// An element's name, from the game's element table.
fn element_name(sym: &str) -> String {
    static T: std::sync::OnceLock<Option<dft_sim::elements::ElementTable>> = std::sync::OnceLock::new();
    let t = T.get_or_init(|| dft_sim::elements::ElementTable::load(&crate::data_dir().join("elements.toml").to_string_lossy()).ok());
    t.as_ref().and_then(|t| t.index(sym).map(|i| t.list[i].name.clone())).unwrap_or_else(|| sym.to_string())
}

#[allow(dead_code)]
fn forge(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign) {
    let spec = c.spec.clone().unwrap();
    let (area, bpx) = frame(ui, screen, "STELLAR FORGE", &format!("HELD {}   CORE VALUE {:.0}", crate::travel::mass(c.master.mass_kg()), c.master.core_value));
    let mut y = area.min.y;
    let mut buy = None;
    for u in &spec.upgrade {
        let lvl = c.master.level(&u.key);
        let painter = ui.painter().clone();
        crate::blockfont::text(&painter, pos2(area.min.x, y), egui::Align2::LEFT_TOP, &u.name.to_uppercase(), bpx * 1.5, INK, Some(SHADOW));
        // Its level as pips.
        for p in 0..u.max {
            let r = Rect::from_min_size(pos2(area.min.x + 130.0 * bpx + p as f32 * 5.0 * bpx, y + 2.0 * bpx), vec2(3.0 * bpx, 6.0 * bpx));
            painter.rect_filled(r, 0.0, if p < lvl { c32(crate::energy_art::FIRE.0[2]) } else { FAINT });
        }
        crate::blockfont::text(&painter, pos2(area.min.x, y + 14.0 * bpx), egui::Align2::LEFT_TOP, &u.does.to_uppercase(), bpx, DIM, None);
        let now = match u.key.as_str() {
            "warp" => format!("WARP {:.2}  {:.1} C", c.master.warp(&spec), c.master.speed_c(&spec)),
            "pulse" => format!("PULSE {:.1}% A 0.1 LY TRIP", c.master.pulse_share(&spec, 0.1) * 100.0),
            "brood" => format!("STARTER {}", crate::travel::mass(c.starter_kg())),
            "survey" => format!("{} SAMPLES", spec.survey.samples[(lvl as usize).min(spec.survey.samples.len() - 1)]),
            "breadth" => format!("{} ELEMENTS READ", spec.survey.breadth + lvl),
            _ => String::new(),
        };
        let r = Rect::from_min_size(pos2(area.max.x - 150.0 * bpx, y), vec2(150.0 * bpx, 16.0 * bpx));
        crate::blockfont::text(&painter, pos2(r.min.x - 10.0 * bpx, y + 4.0 * bpx), egui::Align2::RIGHT_TOP, &now, bpx, INK, None);
        match c.master.cost(&spec, &u.key) {
            Some((kg, cores)) => {
                let can = kg <= c.master.mass_kg() && cores <= c.master.core_value;
                let label = match (kg > 0.0, cores > 0.0) {
                    (true, true) => format!("{}  {:.0} CORE", crate::travel::mass(kg), cores),
                    (true, false) => crate::travel::mass(kg),
                    _ => format!("{cores:.0} CORE"),
                };
                if block_button(ui, r, &label, bpx, can) {
                    buy = Some(u.key.clone());
                }
            }
            None => {
                crate::blockfont::text(&painter, r.center(), egui::Align2::CENTER_CENTER, "AT ITS MOST", bpx, DIM, None);
            }
        }
        y += 30.0 * bpx;
    }
    if let Some(k) = buy {
        c.buy(&k);
    }
    // The meta tree's places, sealed (a placeholder: "Meta upgrades will be a whole project in itself").
    y += 6.0 * bpx;
    let painter = ui.painter();
    crate::blockfont::text(painter, pos2(area.min.x, y), egui::Align2::LEFT_TOP, "SEALED", bpx * 1.5, FAINT, None);
    y += 14.0 * bpx;
    for s in ["SAPPERS", "ACCUMULATOR", "TUNNELERS", "MORE PATHS", "FINER SHARES", "BIGGER BODIES"] {
        crate::blockfont::text(painter, pos2(area.min.x, y), egui::Align2::LEFT_TOP, s, bpx, FAINT, None);
        y += 10.0 * bpx;
    }
}

fn wheel(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign) {
    // (A placeholder, Benjamin 31 Dec: "a placeholder lottery system that can cut a run by up to
    // 25 percent when fully utilized". Mutations stay for the galaxy; nothing depends on them.)
    let (area, bpx) = frame(ui, screen, "EVOLUTIONARY ACCELERATOR", "PERMANENT MUTATIONS");
    let m = &c.master;
    let cost = m.spin_cost();
    let can = cost <= m.core_value + 1e-9;
    let lines = [
        format!("MUTATIONS HELD  {}", m.luck),
        format!("RUNS  {:.0}% SHORTER", m.luck_cut() * 100.0),
        format!("SPINS  {}", m.spins),
        String::new(),
        format!("NEXT SPIN  {:.1} CORE VALUE   ({:.1} HELD)", cost, m.core_value),
    ];
    {
        let painter = ui.painter();
        for (i, l) in lines.iter().enumerate() {
            crate::blockfont::text(painter, pos2(area.center().x, area.min.y + 30.0 * bpx + i as f32 * 12.0 * bpx), egui::Align2::CENTER_TOP, l, bpx * 1.5, if i == 0 { INK } else { DIM }, None);
        }
    }
    let r = Rect::from_center_size(pos2(area.center().x, area.min.y + 110.0 * bpx), vec2(90.0 * bpx, 16.0 * bpx));
    if block_button(ui, r, "SPIN", bpx, can) {
        let took = c.master.spin();
        c.save();
        c.msg = Some(match took {
            Ok(true) => "A MUTATION TOOK HOLD".into(),
            Ok(false) => "NOTHING TOOK".into(),
            Err(e) => e.to_uppercase(),
        });
    }
}
