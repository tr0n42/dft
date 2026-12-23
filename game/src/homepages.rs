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
use dft_sim::noise::{hash, unit};

const INK: Color32 = Color32::from_rgb(214, 206, 188);
const DIM: Color32 = Color32::from_rgb(130, 124, 114);
const FAINT: Color32 = Color32::from_rgb(70, 68, 64);
const WARN: Color32 = Color32::from_rgb(220, 140, 90);
const SHADOW: Color32 = Color32::from_rgb(8, 8, 10);

fn c32(c: [f32; 3]) -> Color32 {
    Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8)
}

fn c8(c: [u8; 3]) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

/// The grade's colour, by heat from cold iron to white (the art director's C4r: no blue or
/// purple, no loot rainbow): F FIRE 6, D 5, C 4, B 3, A 2, S 1, S+ and S++ 0.
fn grade_colour(g: &str) -> Color32 {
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

fn mins(s: f64) -> String {
    format!("{:.0}", s / 60.0)
}

/// The page's frame: black, its title, the way back. Returns the content's rect and the block size.
fn frame(ui: &mut egui::Ui, screen: Rect, title: &str, sub: &str) -> (Rect, f32) {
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
fn block_button(ui: &mut egui::Ui, r: Rect, s: &str, bpx: f32, on: bool) -> bool {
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
            Page::Survey => out = survey(ui, screen, c, art, now),
            Page::Archive => archive(ui, screen, c),
            Page::Hoard => hoard(ui, screen, c, art),
            Page::Forge => forge(ui, screen, c),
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

/// A body's slice at the survey's resolution (C2): cells 8, 4, 2 or 1 blocks a side by level,
/// some unknown (dark) at the lowest levels. RGBA, n x n.
fn slice(planet: &dft_sim::planet::Planet, n: usize, level: u32, seed: u64) -> Vec<u8> {
    let rgb = dft_sim::render::whole(planet, n as u32);
    let cell = match level {
        0 => 8,
        1 => 4,
        2 => 2,
        _ => 1,
    };
    let unknown = match level {
        0 => 0.3,
        1 => 0.15,
        2 => 0.06,
        _ => 0.0,
    };
    let space = |c: [u8; 3]| (c[0] as u32 + c[1] as u32 + c[2] as u32) < 36;
    let mut out = vec![0u8; n * n * 4];
    for cy in (0..n).step_by(cell) {
        for cx in (0..n).step_by(cell) {
            // The cell's colour: its middle sample (noise, never blur), or unknown.
            let (mx, my) = ((cx + cell / 2).min(n - 1), (cy + cell / 2).min(n - 1));
            let k = (my * n + mx) * 3;
            let c = [rgb[k], rgb[k + 1], rgb[k + 2]];
            if space(c) {
                continue;
            }
            let dark = unit(hash(seed, cx as i64, cy as i64, 0x5C)) < unknown;
            let col = if dark { [30, 26, 28] } else { c };
            for y in cy..(cy + cell).min(n) {
                for x in cx..(cx + cell).min(n) {
                    let kk = (y * n + x) * 3;
                    if space([rgb[kk], rgb[kk + 1], rgb[kk + 2]]) {
                        continue;
                    }
                    out[(y * n + x) * 4..(y * n + x) * 4 + 4].copy_from_slice(&[col[0], col[1], col[2], 255]);
                }
            }
        }
    }
    out
}

fn survey(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign, art: &mut HomeArt, now: f64) -> Option<Target> {
    let lvl = c.master.level("survey");
    let sub = format!("SURVEY {}   {} SAMPLES   WARP {:.2}", lvl, c.spec().survey.samples[(lvl as usize).min(5)], c.master.warp(c.spec()));
    let (area, bpx) = frame(ui, screen, "GATEWAY", &sub);
    let offers = match c.offer() {
        None => {
            let dots = ".".repeat(((now * 3.0) as usize) % 4);
            crate::blockfont::text(ui.painter(), area.center(), egui::Align2::CENTER_CENTER, &format!("LISTENING{dots}"), bpx * 2.0, DIM, None);
            return None;
        }
        Some(Err(e)) => {
            crate::blockfont::text(ui.painter(), area.center(), egui::Align2::CENTER_CENTER, &e.to_uppercase(), bpx, WARN, None);
            return None;
        }
        Some(Ok(o)) => o,
    };
    let n = offers.len().max(1);
    let col_w = area.width() / n as f32;
    let biggest = offers.iter().map(|o| o.target.radius_m).fold(1.0, f64::max);
    let slice_max = (col_w * 0.5).min(screen.width() * 0.3).min(area.height() * 0.3);
    let mut launch = None;
    for (i, o) in offers.iter().enumerate() {
        let t = &o.target;
        let s = &o.survey;
        let x0 = area.min.x + col_w * i as f32;
        let card = Rect::from_min_size(pos2(x0 + 4.0 * bpx, area.min.y), vec2(col_w - 8.0 * bpx, area.height() - 30.0 * bpx));
        let resp = ui.allocate_rect(card, egui::Sense::click());
        if resp.clicked() {
            c.pick = Some(i);
            c.msg = None;
        }
        let picked = c.pick == Some(i);
        let dim = c.pick.is_some() && !picked;
        let ink = if dim { DIM } else { INK };
        let painter = ui.painter();
        if picked || resp.hovered() {
            painter.rect_filled(card, 0.0, if picked { Color32::from_rgb(20, 18, 16) } else { Color32::from_rgb(12, 12, 13) });
        }
        // C1/C2: the slice, true to size among the three.
        let key = format!("{}-{}", t.name, lvl);
        if !art.thumbs.contains_key(&key) {
            let px = slice(&o.planet, 128, lvl, t.seed);
            let img = egui::ColorImage::from_rgba_unmultiplied([128, 128], &px);
            let tex = ui.ctx().load_texture(key.clone(), img, egui::TextureOptions::NEAREST);
            art.thumbs.insert(key.clone(), tex);
        }
        let size = (slice_max * (t.radius_m / biggest) as f32).max(16.0 * bpx);
        let size = (size / bpx).round() * bpx;
        let sc = pos2(card.center().x, card.min.y + slice_max / 2.0 + 4.0 * bpx);
        if let Some(tex) = art.thumbs.get(&key) {
            painter.image(tex.id(), Rect::from_center_size(sc, vec2(size, size)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), if dim { Color32::from_gray(150) } else { Color32::WHITE });
        }
        let mut y = card.min.y + slice_max + 12.0 * bpx;
        let left = card.min.x + 6.0 * bpx;
        crate::blockfont::text(painter, pos2(left, y), egui::Align2::LEFT_TOP, &t.name, bpx * 2.0, ink, Some(SHADOW));
        // C4: the grade, stamped.
        crate::blockfont::text(painter, pos2(card.max.x - 6.0 * bpx, y - 2.0 * bpx), egui::Align2::RIGHT_TOP, &t.grade, bpx * 3.0, if dim { DIM } else { grade_colour(&t.grade) }, Some(SHADOW));
        y += 17.0 * bpx;
        let blurb = c.spec().kind.iter().find(|k| k.name == t.kind).map(|k| k.blurb.to_uppercase()).unwrap_or_default();
        crate::blockfont::text(painter, pos2(left, y), egui::Align2::LEFT_TOP, &t.kind.to_uppercase(), bpx, ink, None);
        y += 9.0 * bpx;
        // (Cut to the card's width.)
        let mut blurb = blurb;
        while blurb.len() > 4 && crate::blockfont::measure(&blurb, bpx).x > card.width() - 12.0 * bpx {
            blurb.pop();
        }
        crate::blockfont::text(painter, pos2(left, y), egui::Align2::LEFT_TOP, &blurb, bpx, DIM, None);
        y += 12.0 * bpx;
        let row = |painter: &egui::Painter, y: f32, k: &str, v: &str| {
            crate::blockfont::text(painter, pos2(left, y), egui::Align2::LEFT_TOP, k, bpx, DIM, None);
            crate::blockfont::text(painter, pos2(left + 54.0 * bpx, y), egui::Align2::LEFT_TOP, v, bpx, ink, None);
        };
        row(painter, y, "DISTANCE", &format!("{:.3} LY   {:.0} DAYS", t.ly, c.master.trip_days(c.spec(), t.ly)));
        y += 10.0 * bpx;
        row(painter, y, "ACROSS", &format!("{:.0} M", t.radius_m * 2.0));
        y += 11.0 * bpx;
        let core = match (&s.core, s.purity) {
            (Some(k), Some(p)) => format!("{}  {:.0}% PURE", k.to_uppercase(), p * 100.0),
            (Some(k), None) => k.to_uppercase(),
            _ => "?".into(),
        };
        row(painter, y, "CORE", &core);
        y += 11.0 * bpx;
        row(painter, y, "TO CORE", &format!("{}-{} MIN", mins(t.eta_s.0), mins(t.eta_s.2)));
        y += 9.0 * bpx;
        // C5: the estimate as a block bar, solid where sure, dithered at its ends (scale 0-120 min).
        let bar_w = card.width() - 12.0 * bpx;
        let blocks = (bar_w / bpx) as i32;
        let to_b = |s: f64| ((s / 60.0 / 120.0).clamp(0.0, 1.0) * blocks as f64) as i32;
        let (b0, b1, b2) = (to_b(t.eta_s.0), to_b(t.eta_s.1), to_b(t.eta_s.2));
        for b in 0..blocks {
            let r = Rect::from_min_size(pos2(left + b as f32 * bpx, y), vec2(bpx, bpx * 2.0));
            let sure = (b - b1).abs() <= (b2 - b0) / 6;
            let inside = b >= b0 && b <= b2;
            let col = if inside && (sure || (b + (y / bpx) as i32) % 2 == 0) { if dim { DIM } else { c32(crate::parts::TEMPER[0]) } } else if b % 10 == 0 { FAINT } else { Color32::from_rgb(24, 24, 26) };
            painter.rect_filled(r, 0.0, col);
        }
        y += 8.0 * bpx;
        // C3: the elements as a drill core: a strip of bands by share, unsure ones hatched.
        let listed: f64 = s.elements.iter().map(|e| e.share).sum::<f64>().max(1e-9);
        let core_h = (s.elements.len() as f32 * 8.0 * bpx).min(card.max.y - y - 2.0 * bpx).max(12.0 * bpx);
        let mut cy = y;
        for (ei, e) in s.elements.iter().enumerate() {
            let hgt = ((e.share / listed) as f32 * core_h).max(7.0 * bpx);
            let hgt = (hgt / bpx).round() * bpx;
            let hue = unit(hash(e.symbol.bytes().map(|b| b as u64).sum(), 1, 2, 3));
            let base = [0.35 + 0.3 * hue as f32, 0.3 + 0.15 * (1.0 - hue) as f32, 0.28];
            for by in 0..(hgt / bpx) as i32 {
                for bx in 0..6 {
                    let hatch = !e.sure && (bx + by) % 3 == 0;
                    let col = if hatch { Color32::from_rgb(20, 18, 20) } else { c32([base[0] * if by == 0 { 1.2 } else { 1.0 }, base[1], base[2]]) };
                    painter.rect_filled(Rect::from_min_size(pos2(left + bx as f32 * bpx, cy + by as f32 * bpx), vec2(bpx, bpx)), 0.0, if dim { col.gamma_multiply(0.6) } else { col });
                }
            }
            let label = format!("{}{}  {:.2}%", e.symbol.to_uppercase(), if e.sure { "" } else { "?" }, e.share * 100.0);
            crate::blockfont::text(painter, pos2(left + 10.0 * bpx, cy + hgt / 2.0), egui::Align2::LEFT_CENTER, &label, bpx, ink, None);
            cy += hgt;
            let _ = ei;
        }
    }
    // Send the starter swarm.
    let kg = c.starter_kg();
    let painter = ui.painter();
    let by = area.max.y - 22.0 * bpx;
    let have = c.master.mass_kg();
    match c.pick {
        Some(i) => {
            let t = offers[i].target.clone();
            let (load, pulse) = c.master.launch_cost(c.spec(), &t, kg);
            let can = load + pulse <= have;
            crate::blockfont::text(painter, pos2(area.center().x, by - 4.0 * bpx), egui::Align2::CENTER_BOTTOM, &format!("STARTER SWARM {}  PULSE {}  HELD {}", crate::travel::mass(load), crate::travel::mass(pulse), crate::travel::mass(have)), bpx, if can { DIM } else { WARN }, None);
            let r = Rect::from_center_size(pos2(area.center().x, by + 8.0 * bpx), vec2(110.0 * bpx, 14.0 * bpx));
            if block_button(ui, r, &format!("SEND TO {}", t.name), bpx, can) {
                art.set_arrival(&offers[i].planet);
                launch = Some(t);
            }
        }
        None => {
            crate::blockfont::text(painter, pos2(area.center().x, by + 8.0 * bpx), egui::Align2::CENTER_CENTER, "PICK A BODY", bpx, DIM, None);
        }
    }
    launch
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

/// A material's class on the hoard page, from what it is.
fn class(m: &dft_sim::materials::Material) -> usize {
    let has = |s: &str| m.composition.iter().any(|(e, f)| e == s && *f > 0.05);
    let rare = m.composition.iter().any(|(e, f)| !matches!(e.as_str(), "O" | "Si" | "Mg" | "Fe" | "Al" | "Ca" | "Na" | "K" | "H" | "C" | "S" | "Ni" | "Ti" | "Cr" | "Mn" | "P") && *f > 0.02);
    if rare {
        3
    } else if m.density > 5000.0 {
        1
    } else if has("H") || m.density < 1500.0 {
        2
    } else {
        0
    }
}

const CLASSES: [&str; 4] = ["ROCK", "METAL", "ICE", "ORE"];

fn hoard(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign, art: &mut HomeArt) {
    let m = c.master.clone();
    let (area, bpx) = frame(ui, screen, "HOARD", &format!("HELD {}   BUILT {}   SENT {}   PULSED {}", crate::travel::mass(m.mass_kg()), crate::travel::mass(m.built_kg), crate::travel::mass(m.sent_kg), crate::travel::mass(m.pulsed_kg)));
    let centre = pos2(area.center().x, area.min.y + area.height() * 0.46);
    let span = area.width().min(area.height() * 1.6);
    let ring = span * 0.16;
    let mut held: Vec<(String, f64, usize, [u8; 3])> = Vec::new();
    for (name, kg) in &m.hold {
        if *kg <= 0.0 {
            continue;
        }
        let (cl, col) = {
            let mats = art.mats();
            match mats.id(name) {
                Ok(id) => (class(mats.get(id)), mats.get(id).colour),
                Err(_) => (0, [110, 100, 90]),
            }
        };
        held.push((name.clone(), *kg, cl, col));
    }
    held.sort_by(|a, b| b.1.total_cmp(&a.1));
    let total: f64 = held.iter().map(|x| x.1).sum::<f64>().max(1.0);
    let painter = ui.painter().clone();
    let block = |p: Pos2| Rect::from_min_size(pos2((p.x / bpx).round() * bpx, (p.y / bpx).round() * bpx), vec2(bpx, bpx));
    // A node of matter: a blocky disc filled with its colour's grain, a lit lip on top.
    let node = |p: Pos2, r: f32, col: [u8; 3], seed: u64| {
        let n = (r / bpx).round() as i32;
        for dy in -n..=n {
            for dx in -n..=n {
                if dx * dx + dy * dy > n * n {
                    continue;
                }
                let g = 0.82 + 0.36 * unit(hash(seed, dx as i64, dy as i64, 0x6A));
                let lip = dy < -n + 2;
                let k = g * if lip { 1.2 } else { 1.0 };
                let cc = [(col[0] as f64 * k).min(255.0) as u8, (col[1] as f64 * k).min(255.0) as u8, (col[2] as f64 * k).min(255.0) as u8];
                painter.rect_filled(block(pos2(p.x + dx as f32 * bpx, p.y + dy as f32 * bpx)), 0.0, c8(cc));
            }
        }
    };
    // Dark sinew from a to b, sagging (M2).
    let sinew = |a: Pos2, b: Pos2| {
        let n = ((b - a).length() / bpx) as i32;
        let sag = (b - a).length() * 0.12;
        for k in 0..=n {
            let u = k as f32 / n.max(1) as f32;
            let p = a + (b - a) * u + vec2(0.0, sag * 4.0 * u * (1.0 - u));
            painter.rect_filled(block(p), 0.0, c32(crate::parts::PRIMER[3]));
        }
    };
    let mut hover: Option<(String, f64, Pos2)> = None;
    let pointer = ui.ctx().pointer_hover_pos();
    // (The classes there are, evenly round the hoard.)
    let present: Vec<usize> = (0..CLASSES.len()).filter(|&ci| held.iter().any(|x| x.2 == ci)).collect();
    let step = std::f32::consts::TAU / present.len().max(1) as f32;
    for (pi, &ci) in present.iter().enumerate() {
        let name = CLASSES[ci];
        let a = -std::f32::consts::FRAC_PI_2 + pi as f32 * step + 0.35;
        let cp = centre + vec2(a.cos(), a.sin() * 0.62) * ring;
        let members: Vec<_> = held.iter().filter(|x| x.2 == ci).collect();
        sinew(centre, cp);
        let ckg: f64 = members.iter().map(|x| x.1).sum();
        for (k, (mname, kg, _, col)) in members.iter().enumerate() {
            // (Fanned out over the class's quarter, alternately near and far.)
            let spread = (members.len() as f32 * 0.4).min(step * 0.8);
            let b = a + if members.len() > 1 { (k as f32 / (members.len() - 1) as f32 - 0.5) * spread } else { 0.0 };
            let mp = centre + vec2(b.cos(), b.sin() * 0.62) * ring * (2.0 + 0.45 * (k % 2) as f32);
            sinew(cp, mp);
            let r = (bpx * 3.0 + (kg / total).sqrt() as f32 * ring * 0.45).min(ring * 0.42);
            node(mp, r, *col, hash(k as u64, ci as i64, 0, 7));
            if pointer.is_some_and(|p| (p - mp).length() <= r + bpx) {
                hover = Some((mname.clone(), *kg, mp));
            }
            crate::blockfont::text(&painter, pos2(mp.x, mp.y + r + 3.0 * bpx), egui::Align2::CENTER_TOP, &mname.to_uppercase(), bpx, DIM, None);
        }
        node(cp, bpx * 5.0, [70, 64, 58], ci as u64);
        crate::blockfont::text(&painter, pos2(cp.x, cp.y + 7.0 * bpx), egui::Align2::CENTER_TOP, &format!("{name}  {}", crate::travel::mass(ckg)), bpx, INK, Some(SHADOW));
    }
    node(centre, bpx * 8.0, [96, 84, 66], 99);
    // The elements gathered, commonest first; the vault.
    let mut els: Vec<(&String, &f64)> = m.elements.iter().collect();
    els.sort_by(|a, b| b.1.total_cmp(a.1));
    let ey = area.max.y - 26.0 * bpx;
    crate::blockfont::text(&painter, pos2(area.min.x, ey - 12.0 * bpx), egui::Align2::LEFT_TOP, "ELEMENTS GATHERED", bpx, DIM, None);
    let mut x = area.min.x;
    for (e, kg) in els.iter().take(24) {
        let s = format!("{} {}", e.to_uppercase(), crate::travel::mass(**kg));
        let w = crate::blockfont::measure(&s, bpx).x + 8.0 * bpx;
        if x + w > area.max.x {
            break;
        }
        crate::blockfont::text(&painter, pos2(x, ey), egui::Align2::LEFT_TOP, &s, bpx, INK, None);
        x += w;
    }
    let mut vault: std::collections::BTreeMap<String, (u32, f64)> = Default::default();
    for core in &m.cores {
        let v = vault.entry(core.name.to_uppercase()).or_default();
        v.0 += 1;
        v.1 += core.value;
    }
    let vs: Vec<String> = vault.iter().map(|(k, (n, v))| format!("{k} x{n}  {v:.0}")).collect();
    crate::blockfont::text(&painter, pos2(area.min.x, ey + 12.0 * bpx), egui::Align2::LEFT_TOP, &format!("VAULT  {}   VALUE HELD {:.0}", vs.join("   "), m.core_value), bpx, DIM, None);
    // The hovered node's card.
    if let Some((name, kg, p)) = hover {
        let gathered = m.gathered.get(&name).copied().unwrap_or(0.0);
        let comp: Vec<String> = {
            let mats = art.mats();
            mats.id(&name).map(|id| {
                let mut c: Vec<(String, f64)> = mats.get(id).composition.iter().map(|(k, v)| (k.clone(), *v)).collect();
                c.sort_by(|a, b| b.1.total_cmp(&a.1));
                c.iter().take(4).map(|(e, f)| format!("{} {:.0}%", e.to_uppercase(), f * 100.0)).collect()
            }).unwrap_or_default()
        };
        let lines = [name.to_uppercase(), format!("HELD {}", crate::travel::mass(kg)), format!("GATHERED {}", crate::travel::mass(gathered)), comp.join("  ")];
        let w = lines.iter().map(|l| crate::blockfont::measure(l, bpx).x).fold(0.0, f32::max) + 12.0 * bpx;
        let r = Rect::from_min_size(p + vec2(14.0 * bpx, -6.0 * bpx), vec2(w, 46.0 * bpx));
        painter.rect_filled(r, 0.0, Color32::from_rgb(16, 15, 15));
        for (i, l) in lines.iter().enumerate() {
            crate::blockfont::text(&painter, pos2(r.min.x + 6.0 * bpx, r.min.y + 5.0 * bpx + i as f32 * 10.0 * bpx), egui::Align2::LEFT_TOP, l, bpx, if i == 0 { INK } else { DIM }, None);
        }
    }
}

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

fn wheel(ui: &mut egui::Ui, screen: Rect, _c: &mut Campaign) {
    let (area, bpx) = frame(ui, screen, "EVOLUTIONARY ACCELERATOR", "PERMANENT UPGRADES");
    let painter = ui.painter();
    let lines = ["THE EXPERIMENTS ARE NOT READY.", "", "IT WILL MUTATE THE SWARM FOR CORES AND RARE MATTER,", "AND WHAT TAKES HOLD STAYS FOR GOOD.", "", "NOT YET."];
    for (i, l) in lines.iter().enumerate() {
        crate::blockfont::text(painter, pos2(area.center().x, area.min.y + 40.0 * bpx + i as f32 * 12.0 * bpx), egui::Align2::CENTER_TOP, l, bpx * 1.5, if i == 0 { INK } else { DIM }, None);
    }
}
