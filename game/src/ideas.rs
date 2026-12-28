//! The Stellar Forge's page: the swarm's ideas, a web of thought bubbles (Benjamin, 23 Dec 2026:
//! "in the Meta upgrade screen, don't allow me to actually upgrade anything, but create a web not
//! unlike the current research menu and organize features and drones and other stuff as ideas
//! about where you'd place them. Put the Meta tree fully visible for now ... I just want to see an
//! overview of all the items in game, so we can discuss them one by one"; "The visual objective for
//! the meta upgrades would be something akin to thought bubbles instead of cellular automata. Ideas
//! that the swarm comes up with that it invests in implementing through both material investment
//! and core investment").
//!
//! Every idea talked about is in data/meta-tree.toml (sorted by the game-flow critic into the meta
//! tree, the run tree and the lottery; docs/design/meta-tree.md). Each is a bubble, lumpy at its
//! edge like a cloud, drawn in blocks: hollow while it is only an idea, half full when partly
//! built, full when built. It hangs off the idea it follows by a trail of bubbles growing toward it,
//! out of the swarm's mind in the middle. Rings are the stages of the journey (the first meals near
//! home out to the endgame); sectors are the branches. Drag to pan, wheel to zoom, hover for the
//! card. Nothing can be bought here yet.
use crate::campaign::Campaign;
use crate::home::HomeArt;
use crate::homepages::{DIM, FAINT, INK, c32, frame};
use bevy_egui::egui::{self, Color32, Pos2, Rect, pos2, vec2};
use dft_sim::meta_tree::Node;

/// What the page keeps: the ideas, the tab, the view, and each tab's laid-out web.
#[derive(Default)]
pub struct IdeasState {
    nodes: Option<Result<Vec<Node>, String>>,
    loaded_at: Option<std::time::SystemTime>,
    tab: usize,
    pan: egui::Vec2,
    zoom: f32,
    laid: Vec<Option<(Vec<(usize, Pos2, f32)>, [f32; 6])>>,
}

// (PROVISION, the base branch for carrying more home and starting with more: Benjamin, 28 Dec.)
const BRANCHES: [&str; 10] = ["PROVISION", "SWARM", "HULLS", "ORBITAL", "MACHINES", "WEAPONS", "POWER", "MATTER", "VOYAGE", "KNOWLEDGE"];
const TABS: [(&str, &str); 3] = [("META", "meta"), ("IN-RUN", "run"), ("ACCELERATOR", "lottery")];
const STAGES: [&str; 6] = ["FIRST MEALS", "NEAR SPACE", "WIDER FIELDS", "SMALL WORLDS", "PLANETS", "ENDGAME"];

fn branch_colour(b: &str) -> Color32 {
    match b {
        "PROVISION" => c32(crate::parts::VERDI[0]),
        "SWARM" => Color32::from_rgb(214, 206, 188),
        "HULLS" => c32(crate::parts::RUST[0]),
        "ORBITAL" => c32(crate::parts::TEMPER[3]),
        "MACHINES" => c32(crate::parts::STEEL[0]),
        "WEAPONS" => c32(crate::energy_art::FIRE.0[3]),
        "POWER" => c32(crate::energy_art::PLASMA.0[2]),
        "MATTER" => c32(crate::parts::BRASS[0]),
        "VOYAGE" => c32(crate::energy_art::ION.0[2]),
        _ => {
            let h = crate::galaxy::hubble(0.28);
            Color32::from_rgb((h[0] * 255.0) as u8, (h[1] * 255.0) as u8, (h[2] * 255.0) as u8)
        }
    }
}

fn hash01(s: &str, k: u64) -> f32 {
    let mut h: u64 = 0xcbf29ce484222325 ^ k;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// The web is wider than tall, to use the screen.
const STRETCH: f32 = 1.8;


/// A name broken into lines of at most `w` pixels at `size`.
fn lines_of(name: &str, size: f32, w: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in name.split_whitespace() {
        let next = if cur.is_empty() { word.to_string() } else { format!("{cur} {word}") };
        if crate::blockfont::measure(&next, size).x > w && !cur.is_empty() {
            lines.push(std::mem::take(&mut cur));
            cur = word.to_string();
        } else {
            cur = next;
        }
    }
    lines.push(cur);
    lines
}

/// Lay a tab's ideas out in screen pixels (at zoom 1): each idea a box for its bubble and its name
/// under it; a ring for each stage, big enough to hold its boxes round it, the ideas spread evenly
/// in branch order; then the boxes pushed apart until none overlap. Returns the places (the
/// bubble's middle and radius) and the rings' radii (x; y is less by the stretch).
fn lay(nodes: &[Node], tree: &str, bpx: f32) -> (Vec<(usize, Pos2, f32)>, [f32; 6]) {
    let mine: Vec<usize> = (0..nodes.len()).filter(|&i| nodes[i].tree == tree).collect();
    let border = |b: &str| BRANCHES.iter().position(|x| *x == b).unwrap_or(BRANCHES.len());
    let lsize = bpx * LABEL;
    // Each idea's bubble radius and box (w, h), the bubble at the box's top.
    let boxes: Vec<(f32, f32, f32)> = mine
        .iter()
        .map(|&i| {
            let r = (9.0 + nodes[i].name.len() as f32 * 0.25).clamp(9.0, 15.0) * bpx / 4.0;
            let ls = lines_of(&nodes[i].name, lsize, 34.0 * bpx);
            let lw = ls.iter().map(|l| crate::blockfont::measure(l, lsize).x).fold(0.0, f32::max);
            (r, lw.max(2.0 * r) + 4.0 * bpx, 2.0 * r + ls.len() as f32 * 8.5 * lsize + 3.0 * bpx)
        })
        .collect();
    let mut place: Vec<(usize, Pos2, f32, f32, f32)> = Vec::new(); // id, middle of box, r, w, h
    let mut rings = [0.0f32; 6];
    let mut prev = 26.0 * bpx;
    for stage in 1..=6u32 {
        let mut group: Vec<usize> = (0..mine.len()).filter(|&k| nodes[mine[k]].stage.clamp(1, 6) == stage).collect();
        group.sort_by_key(|&k| (border(&nodes[mine[k]].branch), nodes[mine[k]].id.clone()));
        // (Round an ellipse of radii R and R/STRETCH: about pi R (1 + 1/STRETCH).)
        let foot: f32 = group.iter().map(|&k| boxes[k].1 + 2.0 * bpx).sum();
        let need = foot / (std::f32::consts::PI * (1.0 + 1.0 / STRETCH));
        let r = need.max(prev + 26.0 * bpx);
        rings[stage as usize - 1] = if group.is_empty() { prev } else { r };
        if !group.is_empty() {
            prev = r;
        }
        let n = group.len().max(1);
        let turn = 0.37 * stage as f32;
        for (q, &k) in group.iter().enumerate() {
            let a = -std::f32::consts::FRAC_PI_2 + turn + std::f32::consts::TAU * (q as f32 + 0.5) / n as f32;
            place.push((mine[k], pos2(r * a.cos(), r * a.sin() / STRETCH), boxes[k].0, boxes[k].1, boxes[k].2));
        }
    }
    // Pushed apart: boxes overlapping move apart along the axis they overlap least on.
    let gap = 2.0 * bpx;
    for _ in 0..200 {
        let mut moved = false;
        for a in 0..place.len() {
            for b in (a + 1)..place.len() {
                let (pa, pb) = (place[a].1, place[b].1);
                let ox = (place[a].3 + place[b].3) / 2.0 + gap - (pb.x - pa.x).abs();
                let oy = (place[a].4 + place[b].4) / 2.0 + gap - (pb.y - pa.y).abs();
                if ox > 0.0 && oy > 0.0 {
                    moved = true;
                    if ox / STRETCH < oy {
                        let s = if pb.x >= pa.x { 1.0 } else { -1.0 };
                        place[a].1.x -= s * ox / 2.0;
                        place[b].1.x += s * ox / 2.0;
                    } else {
                        let s = if pb.y >= pa.y { 1.0 } else { -1.0 };
                        place[a].1.y -= s * oy / 2.0;
                        place[b].1.y += s * oy / 2.0;
                    }
                }
            }
        }
        if !moved {
            break;
        }
    }
    // The bubble at the top of its box.
    let out = place.iter().map(|&(i, p, r, _, h)| (i, pos2(p.x, p.y - h / 2.0 + r), r)).collect();
    (out, rings)
}

/// The names under the bubbles, as a share of the page's text size.
const LABEL: f32 = 0.62;

/// The Forge's page: the web of ideas. Nothing is bought here yet.
pub fn page(ui: &mut egui::Ui, screen: Rect, c: &mut Campaign, art: &mut HomeArt, now: f64) {
    let (area, bpx) = frame(ui, screen, "STELLAR FORGE", &format!("THE SWARM'S IDEAS   HELD {}   CORE VALUE {:.0}", crate::travel::mass(c.master.mass_kg()), c.master.core_value));
    let st = &mut art.ideas;
    // The ideas, reread when the file changes (so a sort or an edit shows at once).
    // (DFT_META_TREE=path reads another file, for trying a sort out.)
    let path = std::env::var("DFT_META_TREE").map(std::path::PathBuf::from).unwrap_or_else(|_| crate::data_dir().join("meta-tree.toml"));
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    if st.nodes.is_none() || mtime != st.loaded_at {
        st.loaded_at = mtime;
        st.nodes = Some(if path.exists() { dft_sim::meta_tree::load(&path) } else { Err("THE SWARM IS STILL THINKING".into()) });
        st.laid = vec![None; TABS.len()];
    }
    if st.zoom == 0.0 {
        st.zoom = 1.0;
        // (DFT_IDEAS_TAB=n opens a tab at the start, for filming.)
        if let Some(t) = std::env::var("DFT_IDEAS_TAB").ok().and_then(|v| v.parse::<usize>().ok()) {
            st.tab = t.min(TABS.len() - 1);
        }
    }
    // Tabs.
    let th = 14.0 * bpx;
    let mut x = area.min.x;
    let counts: Vec<usize> = match &st.nodes {
        Some(Ok(n)) => TABS.iter().map(|(_, t)| n.iter().filter(|x| x.tree == *t).count()).collect(),
        _ => vec![0; TABS.len()],
    };
    for (k, (name, _)) in TABS.iter().enumerate() {
        let label = format!("{name} {}", counts[k]);
        let w = crate::blockfont::measure(&label, bpx).x + 16.0 * bpx;
        let r = Rect::from_min_size(pos2(x, area.min.y), vec2(w, th));
        if crate::homepages::block_button(ui, r, &label, bpx, true) && st.tab != k {
            st.tab = k;
            st.pan = egui::Vec2::ZERO;
        }
        if st.tab == k {
            ui.painter().rect_filled(Rect::from_min_size(pos2(r.min.x, r.max.y + bpx), vec2(r.width(), bpx)), 0.0, INK);
        }
        x += w + 6.0 * bpx;
    }
    let body = Rect::from_min_max(pos2(area.min.x, area.min.y + th + 8.0 * bpx), pos2(area.max.x, area.max.y - 24.0 * bpx));
    let nodes = match &st.nodes {
        Some(Ok(n)) => n.clone(),
        Some(Err(e)) => {
            crate::blockfont::text(ui.painter(), body.center(), egui::Align2::CENTER_CENTER, &e.to_uppercase(), bpx * 1.2, DIM, None);
            return;
        }
        None => return,
    };
    let tree = TABS[st.tab].1;
    if st.laid[st.tab].is_none() {
        st.laid[st.tab] = Some(lay(&nodes, tree, bpx));
    }
    let (laid, rings) = st.laid[st.tab].clone().unwrap_or_default();
    // The view: drag pans, the wheel zooms about the pointer.
    let resp = ui.allocate_rect(body, egui::Sense::drag());
    if resp.dragged() {
        st.pan += resp.drag_delta();
    }
    // (Laid out in pixels: fit the whole web, its widest and tallest boxes, to the page.)
    let (mut ex, mut ey) = (1.0f32, 1.0f32);
    for (_, p, r) in &laid {
        ex = ex.max(p.x.abs() + 20.0 * bpx);
        ey = ey.max((p.y - r).abs().max((p.y + r + 20.0 * bpx).abs()));
    }
    let fit = (body.width() / 2.0 / ex).min(body.height() / 2.0 / ey).min(1.5);
    if resp.hovered() {
        let scroll = ui.ctx().input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 {
            let old = st.zoom;
            st.zoom = (st.zoom * (scroll * 0.002).exp()).clamp(0.6, 6.0);
            if let Some(p) = ui.ctx().pointer_hover_pos() {
                let c0 = body.center() + st.pan;
                st.pan += (p - c0) * (1.0 - st.zoom / old);
            }
        }
    }
    let k = fit * st.zoom;
    let centre = body.center() + st.pan;
    let to = |p: Pos2| centre + p.to_vec2() * k;
    let painter = ui.painter().with_clip_rect(body);
    let mut mesh = egui::Mesh::default();
    let blk = |mesh: &mut egui::Mesh, p: Pos2, s: f32, c: Color32| mesh.add_colored_rect(Rect::from_min_size(pos2(p.x.round(), p.y.round()), vec2(s, s)), c);
    let b = (2.0 * bpx * 0.5 * st.zoom.sqrt()).round().max(2.0);
    // The stages: dotted rings, named.
    for (si, name) in STAGES.iter().enumerate() {
        let r = rings[si] * k;
        if r <= 0.0 || (si > 0 && rings[si] == rings[si - 1]) {
            continue;
        }
        let n = (r * std::f32::consts::TAU / (b * 4.0)) as usize;
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            blk(&mut mesh, centre + vec2(a.cos(), a.sin() / STRETCH) * r, b * 0.5, Color32::from_gray(34));
        }
        crate::blockfont::text(&painter, centre + vec2(0.0, -r / STRETCH - 3.0), egui::Align2::CENTER_BOTTOM, name, bpx * 0.7, Color32::from_gray(64), None);
    }
    // The swarm's mind in the middle: a knot of drones, thinking.
    for d in 0..90 {
        let a = now as f32 * (0.4 + hash01("mind", d) * 0.8) + hash01("mind", d + 500) * 6.3;
        let rr = (8.0 + 46.0 * hash01("mind", d + 900).powf(1.5)) * k;
        blk(&mut mesh, centre + vec2(a.cos() * rr, a.sin() * rr * 0.8), b, if d % 11 == 0 { c32(crate::energy_art::ION.0[2]) } else { Color32::from_gray(150) });
    }
    // Where each laid idea sits now (a slow bob).
    let place = |i: usize, p: Pos2| -> Pos2 {
        let id = &nodes[i].id;
        to(p) + vec2((now as f32 * 0.5 + hash01(id, 1) * 6.3).sin() * 3.0, (now as f32 * 0.4 + hash01(id, 2) * 6.3).cos() * 3.0)
    };
    let by_id: std::collections::HashMap<&str, (Pos2, f32)> = laid.iter().map(|(i, p, r)| (nodes[*i].id.as_str(), (place(*i, *p), *r * k))).collect();
    // Trails: from the idea each follows (or the mind), bubbles growing toward it.
    for (i, p, r) in &laid {
        let n = &nodes[*i];
        let to_p = place(*i, *p);
        let (from, fr) = n.after.iter().find_map(|a| by_id.get(a.as_str()).copied()).unwrap_or((centre, 50.0 * k));
        let d = to_p - from;
        let len = d.length();
        if len < 1.0 {
            continue;
        }
        let u = d / len;
        let (s0, s1) = (from + u * fr, to_p - u * *r * k);
        let span = (s1 - s0).length();
        let count = (span / (14.0 * k.max(0.3))).clamp(2.0, 9.0) as usize;
        let col = branch_colour(&n.branch).gamma_multiply(0.32);
        for t in 0..count {
            let f = (t as f32 + 0.5) / count as f32;
            let size = (b * (1.0 + 2.0 * f)).round();
            let q = s0 + (s1 - s0) * f;
            // (A tiny ring of blocks: a bubble, not a dot.)
            for (dx, dy) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
                blk(&mut mesh, q + vec2(dx, dy) * size * 0.6 - vec2(size, size) * 0.25, (size * 0.5).max(1.0), col);
            }
        }
    }
    // The bubbles.
    let pointer = ui.ctx().pointer_hover_pos();
    let mut hovered = None;
    for (i, p, r) in &laid {
        let n = &nodes[*i];
        let c = place(*i, *p);
        let rp = r * k;
        let col = branch_colour(&n.branch);
        let (fill, rim) = match n.state.as_str() {
            "built" => (col.gamma_multiply(0.42), col),
            "partly" => (col.gamma_multiply(0.3), col.gamma_multiply(0.85)),
            _ => (Color32::from_rgb(14, 14, 16), col.gamma_multiply(0.7)),
        };
        let over = pointer.is_some_and(|q| (q - c).length() < rp);
        if over {
            hovered = Some(*i);
        }
        let cell = (rp / 9.0).clamp(2.0, 8.0).round();
        let m = (rp / cell).ceil() as i32 + 1;
        let ph = hash01(&n.id, 3) * 6.3;
        for gy in -m..=m {
            for gx in -m..=m {
                let (dx, dy) = (gx as f32 * cell, gy as f32 * cell);
                let a = dy.atan2(dx);
                // A cloud's edge: scallops round the rim.
                let edge = rp * (0.9 + 0.1 * (5.0 * a + ph).sin().abs());
                let dd = (dx * dx + dy * dy).sqrt();
                if dd > edge {
                    continue;
                }
                let on_rim = dd > edge - cell * 1.1;
                let filled = match n.state.as_str() {
                    "partly" => dy > 0.0,
                    _ => true,
                };
                let c2 = if on_rim {
                    if over { INK } else { rim }
                } else if filled {
                    fill
                } else {
                    Color32::from_rgb(14, 14, 16)
                };
                blk(&mut mesh, c + vec2(dx, dy) - vec2(cell, cell) * 0.5, cell, c2);
            }
        }
    }
    painter.add(egui::Shape::mesh(mesh));
    // Names inside, where there is room.
    for (i, p, r) in &laid {
        let n = &nodes[*i];
        let rp = r * k;
        let c = place(*i, *p);
        // (Inside the bubble when it fits; beneath it, in its colour, when the bubble is small.)
        let inside = rp >= 60.0;
        // (The names scale with the web, so they keep inside the boxes they were laid out in.)
        let size = if inside { (rp / 40.0).clamp(0.7, 1.6) * bpx * 0.8 } else { bpx * LABEL * k.min(1.8) };
        let words: Vec<&str> = n.name.split_whitespace().collect();
        let mut lines: Vec<String> = Vec::new();
        let mut cur = String::new();
        for w in words {
            let next = if cur.is_empty() { w.to_string() } else { format!("{cur} {w}") };
            if crate::blockfont::measure(&next, size).x > if inside { rp * 1.6 } else { 34.0 * bpx * k.min(1.8) } && !cur.is_empty() {
                lines.push(std::mem::take(&mut cur));
                cur = w.to_string();
            } else {
                cur = next;
            }
        }
        lines.push(cur);
        let lh = 8.5 * size;
        let y0 = if inside { c.y - lh * lines.len() as f32 / 2.0 } else { c.y + rp + 2.0 };
        let ink = if !inside { branch_colour(&n.branch).gamma_multiply(0.9) } else if n.state == "built" { Color32::from_rgb(20, 18, 16) } else { INK };
        for (li, l) in lines.iter().enumerate() {
            crate::blockfont::text(&painter, pos2(c.x, y0 + li as f32 * lh), egui::Align2::CENTER_TOP, l, size, ink, None);
        }
    }
    // The legend: branches, and what the bubbles' fill means.
    let mut lx = body.min.x;
    let ly = body.max.y + 4.0 * bpx;
    for bn in BRANCHES {
        ui.painter().rect_filled(Rect::from_min_size(pos2(lx, ly + bpx), vec2(5.0 * bpx, 5.0 * bpx)), 0.0, branch_colour(bn));
        crate::blockfont::text(ui.painter(), pos2(lx + 7.0 * bpx, ly), egui::Align2::LEFT_TOP, bn, bpx * 0.8, DIM, None);
        lx += crate::blockfont::measure(bn, bpx * 0.8).x + 16.0 * bpx;
    }
    crate::blockfont::text(ui.painter(), pos2(body.min.x, ly + 10.0 * bpx), egui::Align2::LEFT_TOP, "HOLLOW AN IDEA   BRIGHT RIM APPROVED   HALF PARTLY BUILT   FULL BUILT   DRAG TO MOVE   WHEEL TO ZOOM   HOVER TO READ", bpx * 0.8, FAINT, None);
    // The card.
    if let Some(i) = hovered {
        let n = &nodes[i];
        let state = match n.state.as_str() {
            "built" => "BUILT",
            "partly" => "PARTLY BUILT",
            _ => "AN IDEA",
        };
        let mut lines = vec![n.name.to_uppercase(), format!("{}   {}   STAGE {} {}", state, n.branch, n.stage, STAGES[(n.stage.clamp(1, 6) - 1) as usize]), String::new()];
        lines.extend(wrap(&n.blurb.to_uppercase(), 52));
        if !n.after.is_empty() {
            lines.push(format!("AFTER {}", n.after.iter().filter_map(|a| nodes.iter().find(|x| &x.id == a)).map(|x| x.name.to_uppercase()).collect::<Vec<_>>().join(", ")));
        }
        if tree == "meta" {
            lines.push("TO BE PAID IN MATTER AND CORES".into());
        }
        if !n.source.is_empty() {
            lines.push(String::new());
            lines.extend(wrap(&n.source, 60));
        }
        let at = pointer.unwrap_or(body.center()) + vec2(18.0, 10.0);
        card(ui.painter(), screen, at, &lines, bpx * 0.85);
    }
}

fn wrap(s: &str, n: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    for w in s.split_whitespace() {
        if cur.len() + w.len() + 1 > n && !cur.is_empty() {
            out.push(std::mem::take(&mut cur));
        }
        if !cur.is_empty() {
            cur.push(' ');
        }
        cur.push_str(w);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn card(painter: &egui::Painter, screen: Rect, at: Pos2, lines: &[String], bpx: f32) {
    let w = lines.iter().map(|l| crate::blockfont::measure(l, bpx).x).fold(0.0, f32::max) + 14.0 * bpx;
    let h = 10.0 * bpx + lines.len() as f32 * 9.5 * bpx;
    let mut r = Rect::from_min_size(at, vec2(w, h));
    if r.max.x > screen.max.x {
        r = r.translate(vec2(-(w + 36.0), 0.0));
    }
    if r.max.y > screen.max.y {
        r = r.translate(vec2(0.0, screen.max.y - r.max.y - 4.0));
    }
    painter.rect_filled(r, 0.0, Color32::from_rgb(14, 13, 13));
    painter.rect_filled(Rect::from_min_size(r.min, vec2(r.width(), bpx)), 0.0, DIM);
    for (i, l) in lines.iter().enumerate() {
        crate::blockfont::text(painter, pos2(r.min.x + 7.0 * bpx, r.min.y + 5.0 * bpx + i as f32 * 9.5 * bpx), egui::Align2::LEFT_TOP, l, bpx, if i == 0 { INK } else { DIM }, None);
    }
}
