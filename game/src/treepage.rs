//! The upgrade tree page (Benjamin, 22 Dec 2026): "an upgrade tree page that starts as a single
//! node in the middle against black background (whole screen while the sim runs in real time
//! behind). Then dynamically generate branch nodes from the tree, up to the number of research
//! paths we can take. These first level branch nodes are what we click to allocate more research
//! to them. Clicking on the center node allocates branch research evenly ... Draw these nodes in
//! a neuron network, with ship branches coming off of the drone nodes ... Only show the currently
//! researchable nodes and the greyed out subnode underneath. As we research a node, the whole tree
//! wobbles and forms around that new node to reorganize itself into an increasingly complex web.
//! add some physics to the nodes so they bump around and swing around dynamically"; "the main
//! node and drone nodes are always revealed and clickable."
//!
//! Tab opens and closes it (Esc closes). The web is a spring-and-charge network: each node pulled
//! toward its parent by a spring, every pair pushed apart, damped; the centre pinned. A level done
//! kicks the whole web, hardest near the new node, and it swings and settles into its new shape.
//! Branch nodes: left click adds weight, right click takes it away; the centre sets them even.
//! Drawn in 4 px blocks (no smooth circles or lines): links of blocks, research pulses running out
//! along them to the levels being paid for.
use crate::Run;

/// The in-run AI module on (Benjamin, 31 Dec 2026: "Perhaps the player doesn't want to make
/// in-game choices... he enables the in run AI to do it for him"): the swarm sets the run tree's
/// weights itself (dft-sim Sim::auto_research_weights), every run, until a hand click on the tree.
pub static AUTO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use dft_sim::swarm::BranchView;

pub struct TreePagePlugin;

impl Plugin for TreePagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TreePage>().add_systems(EguiPrimaryContextPass, (fonts, tree_page).chain());
    }
}

/// The game's own font for every panel (blockfont.rs), set once.
fn fonts(mut contexts: EguiContexts, mut done: Local<bool>) -> Result {
    if !*done {
        crate::blockfont::install(contexts.ctx_mut()?);
        *done = true;
    }
    // (Panel text sized to the window: Benjamin, 23 Dec.)
    crate::blockfont::fit(contexts.ctx_mut()?);
    Ok(())
}

/// The block every shape is made of (screen points).
const B: f32 = 4.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Key {
    Centre,
    Branch(usize),
    Line(usize, usize),
    Done(usize, usize, usize),
    Current(usize, usize),
    Next(usize, usize),
}

struct Node {
    key: Key,
    parent: Option<Key>,
    p: egui::Vec2,
    v: egui::Vec2,
    seen: bool,
    /// When it appeared (real s): its children grow out of it a moment after.
    t0: f64,
}

#[derive(Resource, Default)]
pub struct TreePage {
    pub open: bool,
    nodes: Vec<Node>,
    done_seen: usize,
    born: f64,
    /// (DFT_TREE_PAGE=1 opens it at the start: for filming it.)
    forced: bool,
    /// The view: where the web's middle sits from the screen's (points) and its zoom (Benjamin,
    /// 22 Dec: "allow the user to scroll around like they do in game so the tree can be bigger
    /// than the viewport"). Drag with either button pans, the wheel zooms, Home centres it.
    pan: egui::Vec2,
    zoom: f32,
}

impl TreePage {
    fn find(&self, k: Key) -> Option<usize> {
        self.nodes.iter().position(|n| n.key == k)
    }
}

fn colour(b: usize) -> [u8; 3] {
    const C: [[u8; 3]; 8] = [[236, 150, 70], [90, 175, 236], [130, 205, 120], [246, 210, 80], [200, 120, 230], [230, 90, 110], [120, 220, 210], [200, 200, 200]];
    C[b % C.len()]
}

fn rgb(c: [u8; 3], k: f32) -> egui::Color32 {
    egui::Color32::from_rgb((c[0] as f32 * k).min(255.0) as u8, (c[1] as f32 * k).min(255.0) as u8, (c[2] as f32 * k).min(255.0) as u8)
}

/// Snapped to the block grid.
fn snap(p: egui::Pos2) -> egui::Pos2 {
    egui::pos2((p.x / B).round() * B, (p.y / B).round() * B)
}

/// A disc of blocks of radius r (points).
fn disc(painter: &egui::Painter, c: egui::Pos2, r: f32, fill: egui::Color32) {
    let c = snap(c);
    let n = (r / B).ceil() as i32;
    for j in -n..=n {
        for i in -n..=n {
            let (x, y) = (i as f32 * B, j as f32 * B);
            if x * x + y * y <= r * r {
                painter.rect_filled(egui::Rect::from_min_size(egui::pos2(c.x + x - B / 2.0, c.y + y - B / 2.0), egui::vec2(B, B)), 0.0, fill);
            }
        }
    }
}

/// A ring of blocks of radius r, lit from the top clockwise to `lit` (0..1) in `on`, the rest `off`.
fn ring(painter: &egui::Painter, c: egui::Pos2, r: f32, lit: f32, on: egui::Color32, off: egui::Color32) {
    let c = snap(c);
    let n = ((std::f32::consts::TAU * r) / B).round().max(8.0) as i32;
    for k in 0..n {
        let a = k as f32 / n as f32;
        let ang = -std::f32::consts::FRAC_PI_2 + a * std::f32::consts::TAU;
        let p = snap(egui::pos2(c.x + ang.cos() * r, c.y + ang.sin() * r));
        painter.rect_filled(egui::Rect::from_center_size(p, egui::vec2(B, B)), 0.0, if a < lit { on } else { off });
    }
}

/// A link of blocks from a to b, bowed by `bow` (points, sideways), every other block dropped when
/// `dashed`.
fn link(painter: &egui::Painter, a: egui::Pos2, b: egui::Pos2, bow: f32, col: egui::Color32, dashed: bool) {
    let d = b - a;
    let len = d.length().max(1.0);
    let n = (len / B).ceil() as i32;
    let side = egui::vec2(-d.y, d.x) / len;
    let mut last = egui::pos2(f32::NAN, f32::NAN);
    for k in 0..=n {
        if dashed && k % 3 == 2 {
            continue;
        }
        let t = k as f32 / n as f32;
        let p = snap(a + d * t + side * bow * (t * (1.0 - t) * 4.0));
        if p == last {
            continue;
        }
        last = p;
        painter.rect_filled(egui::Rect::from_center_size(p, egui::vec2(B, B)), 0.0, col);
    }
}

/// The point at t (0..1) along a bowed link.
fn along(a: egui::Pos2, b: egui::Pos2, bow: f32, t: f32) -> egui::Pos2 {
    let d = b - a;
    let len = d.length().max(1.0);
    let side = egui::vec2(-d.y, d.x) / len;
    a + d * t + side * bow * (t * (1.0 - t) * 4.0)
}

/// The nodes the tree should show now, each with its parent.
fn wanted(branches: &[BranchView]) -> Vec<(Key, Option<Key>)> {
    let mut v = vec![(Key::Centre, None)];
    for (b, br) in branches.iter().enumerate() {
        v.push((Key::Branch(b), Some(Key::Centre)));
        for (l, ln) in br.lines.iter().enumerate() {
            if !ln.open {
                continue;
            }
            v.push((Key::Line(b, l), Some(Key::Branch(b))));
            let mut up = Key::Line(b, l);
            for k in 0..ln.done.len() {
                v.push((Key::Done(b, l, k), Some(up)));
                up = Key::Done(b, l, k);
            }
            if ln.next.is_some() {
                v.push((Key::Current(b, l), Some(up)));
                if ln.after.is_some() {
                    v.push((Key::Next(b, l), Some(Key::Current(b, l))));
                }
            }
        }
    }
    v
}

/// Its size (radius, points) and its spring's length to its parent.
fn shape(k: Key) -> (f32, f32) {
    match k {
        Key::Centre => (30.0, 0.0),
        Key::Branch(_) => (40.0, 220.0),
        Key::Line(..) => (12.0, 100.0),
        Key::Done(..) => (6.0, 34.0),
        Key::Current(..) => (12.0, 70.0),
        Key::Next(..) => (8.0, 66.0),
    }
}

fn branch_of(k: Key) -> Option<usize> {
    match k {
        Key::Centre => None,
        Key::Branch(b) | Key::Line(b, _) | Key::Done(b, _, _) | Key::Current(b, _) | Key::Next(b, _) => Some(b),
    }
}

fn tree_page(mut contexts: EguiContexts, run: Option<Res<Run>>, mut page: ResMut<TreePage>, keys: Res<ButtonInput<KeyCode>>) -> Result {
    let Some(run) = run else { return Ok(()) };
    let ctx = contexts.ctx_mut()?;
    let (branches, done_n, prize, pips) = {
        let out = run.0.out.lock();
        (out.stats.research.clone(), out.stats.research.iter().map(|b| b.done).sum::<usize>(), out.stats.prize.clone(), out.stats.research_steps.max(1))
    };
    if branches.is_empty() {
        page.open = false;
        return Ok(());
    }
    if !page.forced {
        page.forced = true;
        page.open = std::env::var_os("DFT_TREE_PAGE").is_some();
    }
    // Tab opens and closes it, Esc closes (Benjamin, 22 Dec: "TAB doesn't work to enter or exit
    // the research screen"): read from egui's input as well as the game's (egui takes the keys
    // while any of its widgets has focus, a clicked button too), set aside only while a text box is
    // being typed in; the focus is let go after, so egui doesn't walk its widgets with the Tab.
    // (Not over the campaign's screens: the trip and the home base, campaign.rs.)
    if crate::campaign::COVER.load(std::sync::atomic::Ordering::Relaxed) {
        page.open = false;
        return Ok(());
    }
    let tab = keys.just_pressed(KeyCode::Tab) || ctx.input(|i| i.key_pressed(egui::Key::Tab));
    let esc = keys.just_pressed(KeyCode::Escape) || ctx.input(|i| i.key_pressed(egui::Key::Escape));
    if !ctx.text_edit_focused() && tab {
        page.open = !page.open;
        if page.open {
            page.born = ctx.input(|i| i.time);
        }
        ctx.memory_mut(|m| {
            if let Some(id) = m.focused() {
                m.surrender_focus(id);
            }
        });
    }
    if esc && page.open && !ctx.text_edit_focused() {
        page.open = false;
    }
    if !page.open {
        return Ok(());
    }
    let now = ctx.input(|i| i.time);
    let dt = ctx.input(|i| i.stable_dt).clamp(0.0, 0.05);
    let screen = ctx.content_rect();
    if page.zoom <= 0.0 {
        page.zoom = 0.8;
    }
    if keys.just_pressed(KeyCode::Home) {
        page.pan = egui::Vec2::ZERO;
        page.zoom = 0.8;
    }
    let mid = screen.center() + page.pan;
    let zoom = page.zoom;
    // The nodes: new ones grow out of their parent with a little push; those gone are dropped.
    let want = wanted(&branches);
    for n in page.nodes.iter_mut() {
        n.seen = false;
    }
    let mut kicked: Option<egui::Vec2> = None;
    let nb = branches.len().max(1);
    // (The page grows out from its middle: a node appears only once its parent has been there a
    // moment, so opened for the first time it is one node, then its drones, then their lines.)
    const GROW_S: f64 = 0.18;
    for (k, parent) in &want {
        match page.find(*k) {
            Some(i) => {
                page.nodes[i].seen = true;
                page.nodes[i].parent = *parent;
            }
            None => {
                let up = parent.and_then(|p| page.find(p));
                if parent.is_some() && up.is_none_or(|i| now - page.nodes[i].t0 < GROW_S) {
                    continue;
                }
                let from = up.map(|i| page.nodes[i].p).unwrap_or(egui::Vec2::ZERO);
                let hh = dft_sim::noise::unit(dft_sim::noise::hash(0x7EE, format!("{k:?}").len() as i64, format!("{k:?}").bytes().map(|c| c as i64).sum(), format!("{k:?}").bytes().enumerate().map(|(i, c)| (i as u64 + 1) * c as u64).sum())) as f32;
                let a = match k {
                    Key::Branch(b) => -std::f32::consts::FRAC_PI_2 + *b as f32 * std::f32::consts::TAU / nb as f32,
                    _ => hh * std::f32::consts::TAU,
                };
                let wob = egui::vec2(a.cos(), a.sin());
                let dir = if matches!(k, Key::Branch(_)) || from.length() < 1.0 { wob } else { (from.normalized() + wob * 0.7).normalized() };
                page.nodes.push(Node { key: *k, parent: *parent, p: from + dir * 6.0, v: dir * 320.0, seen: true, t0: now });
                if matches!(k, Key::Done(..)) {
                    kicked = Some(from);
                }
            }
        }
    }
    page.nodes.retain(|n| n.seen);
    // A level done: the whole web jolts, hardest near the new node.
    if done_n != page.done_seen {
        if page.done_seen != 0 || done_n > 0 {
            let at = kicked.unwrap_or(egui::Vec2::ZERO);
            for (i, n) in page.nodes.iter_mut().enumerate() {
                if n.key == Key::Centre {
                    continue;
                }
                let away = n.p - at;
                let d = away.length().max(20.0);
                let jit = ((i as f32 * 2.399).sin(), (i as f32 * 1.713).cos());
                n.v += away / d * (9000.0 / d).min(420.0) + egui::vec2(jit.0, jit.1) * 120.0;
            }
        }
        page.done_seen = done_n;
    }
    // The physics, in a few small steps.
    let steps = 4;
    let h = dt / steps as f32;
    let index: std::collections::HashMap<Key, usize> = page.nodes.iter().enumerate().map(|(i, n)| (n.key, i)).collect();
    for _ in 0..steps {
        let n = page.nodes.len();
        let mut f = vec![egui::Vec2::ZERO; n];
        for i in 0..n {
            for j in (i + 1)..n {
                let d = page.nodes[i].p - page.nodes[j].p;
                let r = d.length().max(6.0);
                let (ri, rj) = (shape(page.nodes[i].key).0, shape(page.nodes[j].key).0);
                // (Falling off as the distance, not its square: a web of fifty nodes keeps open.)
                let push = d / r * ((11000.0 + 80.0 * (ri + rj)) / r).min(1500.0);
                f[i] += push;
                f[j] -= push;
            }
            if let Some(pk) = page.nodes[i].parent
                && let Some(&pi) = index.get(&pk)
            {
                let rest = shape(page.nodes[i].key).1;
                let d = page.nodes[i].p - page.nodes[pi].p;
                let len = d.length().max(0.01);
                let pull = d / len * (len - rest) * 9.0;
                f[i] -= pull;
                f[pi] += pull * 0.35;
                // (Leaves lean away from the middle: the web opens outward.)
                let out = page.nodes[pi].p;
                if out.length() > 1.0 {
                    f[i] += out.normalized() * 30.0;
                }
            }
            // (A gentle pull toward the middle, so it fills the page without piling on its edges.)
            f[i] -= page.nodes[i].p * 0.45;
            // A slow breathing, so the web is never quite still.
            let ph = i as f32 * 1.37;
            f[i] += egui::vec2((now as f32 * 0.7 + ph).sin(), (now as f32 * 0.53 + ph * 1.3).cos()) * 6.0;
            // Each drone node held to its own direction from the middle (Benjamin, 22 Dec: "the
            // whole tree is rotating slowly ... it's hard to follow rotating nodes with a mouse"):
            // the springs pulled a child fully and its parent only a third, so the web turned.
            if let Key::Branch(b) = page.nodes[i].key {
                let a = -std::f32::consts::FRAC_PI_2 + b as f32 * std::f32::consts::TAU / nb as f32;
                let home = egui::vec2(a.cos(), a.sin()) * shape(Key::Branch(b)).1;
                f[i] += (home - page.nodes[i].p) * 8.0;
            }
        }
        for (i, node) in page.nodes.iter_mut().enumerate() {
            if node.key == Key::Centre {
                node.p = egui::Vec2::ZERO;
                node.v = egui::Vec2::ZERO;
                continue;
            }
            node.v += f[i] * h;
            node.v *= (-2.6 * h).exp();
        }
        // (And any turning of the whole web taken out: its spin about the middle removed from
        // every node's speed, so it wobbles and settles but never revolves.)
        let (mut spin, mut inertia) = (0.0f32, 0.0f32);
        for n in page.nodes.iter() {
            spin += n.p.x * n.v.y - n.p.y * n.v.x;
            inertia += n.p.length_sq();
        }
        let w = if inertia > 1.0 { spin / inertia } else { 0.0 };
        for node in page.nodes.iter_mut() {
            if node.key == Key::Centre {
                continue;
            }
            node.v -= egui::vec2(-node.p.y, node.p.x) * w;
            node.p += node.v * h;
            // Kept on the screen.
            // (A wide bound only: the page scrolls.)
            node.p.x = node.p.x.clamp(-4000.0, 4000.0);
            node.p.y = node.p.y.clamp(-4000.0, 4000.0);
        }
    }
    // Drawing: the black page over the running game.
    let total_w: f64 = branches.iter().map(|b| b.weight).sum();
    let resp = egui::Area::new(egui::Id::new("tree-page"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
            let painter = ui.painter_at(rect);
            painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(3, 4, 6));
            let at = |k: Key| -> Option<egui::Pos2> { index.get(&k).map(|&i| mid + page.nodes[i].p * zoom) };
            let bow_of = |k: Key| -> f32 { index.get(&k).map(|&i| (page.nodes[i].v.x - page.nodes[i].v.y) * 0.04).unwrap_or(0.0).clamp(-24.0, 24.0) };
            // Links, then pulses, then nodes.
            for node in &page.nodes {
                let (Some(pk), Some(b)) = (node.parent, branch_of(node.key)) else { continue };
                let (Some(a), Some(z)) = (at(pk), at(node.key)) else { continue };
                let (k, dashed) = match node.key {
                    Key::Next(..) => (0.25, true),
                    Key::Done(..) => (0.55, false),
                    _ => (0.4, false),
                };
                link(&painter, a, z, bow_of(node.key), rgb(colour(b), k), dashed);
            }
            // Research flowing out: from the middle to each branch at work, on to its line and the
            // level being paid for, as many as its share.
            for (b, br) in branches.iter().enumerate() {
                if br.share <= 0.0 {
                    continue;
                }
                let Some(l) = br.lines.iter().position(|ln| ln.next.as_ref().is_some_and(|x| x.applies) && Some(&ln.next.as_ref().unwrap().name) == br.next.as_ref().map(|x| &x.0)) else { continue };
                let mut path: Vec<Key> = vec![Key::Centre, Key::Branch(b), Key::Line(b, l)];
                path.extend((0..br.lines[l].done.len()).map(|k| Key::Done(b, l, k)));
                path.push(Key::Current(b, l));
                let pts: Vec<(egui::Pos2, f32)> = path.iter().filter_map(|k| at(*k).map(|p| (p, bow_of(*k)))).collect();
                if pts.len() < 2 {
                    continue;
                }
                let count = (2.0 + 10.0 * br.share).round() as usize;
                for c in 0..count {
                    let u = ((now * 0.35 + c as f64 / count as f64).fract() * (pts.len() - 1) as f64) as f32;
                    let seg = (u.floor() as usize).min(pts.len() - 2);
                    let p = along(pts[seg].0, pts[seg + 1].0, pts[seg + 1].1, u - seg as f32);
                    painter.rect_filled(egui::Rect::from_center_size(snap(p), egui::vec2(B, B)), 0.0, rgb(colour(b), 1.5));
                }
            }
            // (DFT_TREE_POINTER=x,y: a pointer parked there, for filming the cards.)
            let pointer = resp.hover_pos().or_else(|| {
                let v = std::env::var("DFT_TREE_POINTER").ok()?;
                let (x, y) = v.split_once(',')?;
                Some(egui::pos2(x.trim().parse().ok()?, y.trim().parse().ok()?))
            });
            let bf = |pos: egui::Pos2, al: egui::Align2, t: &str, px: f32, col: egui::Color32| crate::blockfont::text(&painter, pos, al, t, px, col, Some(egui::Color32::from_rgb(2, 3, 4)));
            let mut hovered: Option<Key> = None;
            let mut obstacles: Vec<egui::Rect> = Vec::new();
            let mut labels: Vec<(egui::Pos2, f32, egui::Vec2, String, egui::Color32, Option<(String, egui::Color32)>)> = Vec::new();
            for node in &page.nodes {
                let Some(p) = at(node.key) else { continue };
                let (r, _) = shape(node.key);
                // (Its label is placed after every node is drawn, clear of the others: `labels`.)
                let from = node.parent.and_then(|pk| at(pk)).unwrap_or(mid);
                obstacles.push(egui::Rect::from_center_size(p, egui::vec2(2.0 * r, 2.0 * r)));
                if pointer.is_some_and(|q| (q - p).length() < r + 6.0) {
                    hovered = Some(node.key);
                }
                match node.key {
                    Key::Centre => {
                        disc(&painter, p, r, egui::Color32::from_rgb(110, 225, 200));
                        disc(&painter, p, r * 0.55, egui::Color32::from_rgb(20, 40, 38));
                        let rr = bf(p + egui::vec2(0.0, r + 10.0), egui::Align2::CENTER_TOP, "SWARM", 3.0, egui::Color32::from_rgb(150, 235, 215));
                        obstacles.push(rr);
                    }
                    Key::Branch(b) => {
                        // Its share of research fills it from the bottom, like a tank.
                        let br = &branches[b];
                        let c = colour(b);
                        let share = br.weight / total_w.max(1e-9);
                        tank(&painter, p, r, share as f32, pips, rgb(c, 1.0), rgb(c, 0.16), rgb(c, 0.55));
                        ring(&painter, p, r + 2.0 * B, br.done as f32 / br.total.max(1) as f32, rgb(c, 1.3), rgb(c, 0.22));
                        bf(p, egui::Align2::CENTER_CENTER, &format!("{:.0}%", share * 100.0), 2.0, egui::Color32::WHITE);
                        let rr = bf(p + egui::vec2(0.0, r + 4.0 * B), egui::Align2::CENTER_TOP, &br.name.to_uppercase(), 3.0, rgb(c, 1.15));
                        obstacles.push(rr);
                    }
                    Key::Line(b, l) => {
                        let ln = &branches[b].lines[l];
                        let c = colour(b);
                        disc(&painter, p, r, rgb(c, 0.6));
                        disc(&painter, p, r - B, rgb(c, 0.18));
                        labels.push((p, r, p - from, format!("{} {}/{}", ln.name, ln.done.len(), ln.total), rgb(c, 1.05), None));
                    }
                    Key::Done(b, ..) => {
                        disc(&painter, p, r, rgb(colour(b), 1.0));
                    }
                    Key::Current(b, l) => {
                        let ln = &branches[b].lines[l];
                        let Some(nx) = &ln.next else { continue };
                        let c = colour(b);
                        let paid = nx.paid_kg.min(nx.paid_e) as f32;
                        let lit = if nx.applies { 1.0 } else { 0.45 };
                        disc(&painter, p, r - B, rgb(c, 0.15));
                        ring(&painter, p, r, paid, rgb(c, 1.4 * lit), rgb(c, 0.3 * lit));
                        labels.push((p, r, p - from, nx.name.clone(), rgb(c, lit * 1.15), None));
                    }
                    Key::Next(b, l) => {
                        let ln = &branches[b].lines[l];
                        ring(&painter, p, r, 0.0, egui::Color32::from_gray(80), egui::Color32::from_gray(60));
                        if let Some(name) = &ln.after {
                            labels.push((p, r, p - from, name.clone(), egui::Color32::from_gray(78), None));
                        }
                    }
                }
            }
            // The labels, each where it hits nothing placed before it: below, beside (the far side
            // from its link first), above; failing all, where it hits least.
            let mut placed: Vec<egui::Rect> = obstacles.clone();
            // (Clear of the title, the controls and the prize, top left and right.)
            placed.push(egui::Rect::from_min_size(screen.left_top(), egui::vec2(crate::blockfont::measure("L-CLICK +10%   R-CLICK -10%   SWARM EVEN   DRAG   WHEEL   HOME   TAB BACK", 2.0).x + 40.0, 80.0)));
            placed.push(egui::Rect::from_min_max(screen.right_top() + egui::vec2(-360.0, 0.0), screen.right_top() + egui::vec2(0.0, 56.0)));
            for (p, r, d, text, col, sub) in &labels {
                // (Its name, and under it what it does: 2 px blocks, a line apart.)
                let line = 9.0 * 2.0;
                let size = match sub {
                    Some((t, _)) => egui::vec2(crate::blockfont::measure(text, 2.0).x.max(crate::blockfont::measure(t, 2.0).x), 7.0 * 2.0 + line),
                    None => crate::blockfont::measure(text, 2.0),
                };
                let side = if d.x >= 0.0 { 1.0 } else { -1.0 };
                let tries = [
                    (*p + egui::vec2(0.0, r + 6.0), egui::Align2::CENTER_TOP),
                    (*p + egui::vec2(side * (r + 8.0), 0.0), if side > 0.0 { egui::Align2::LEFT_CENTER } else { egui::Align2::RIGHT_CENTER }),
                    (*p - egui::vec2(side * (r + 8.0), 0.0), if side > 0.0 { egui::Align2::RIGHT_CENTER } else { egui::Align2::LEFT_CENTER }),
                    (*p - egui::vec2(0.0, r + 6.0), egui::Align2::CENTER_BOTTOM),
                ];
                let hits = |rr: egui::Rect| -> f32 { placed.iter().map(|o| { let i = o.intersect(rr); if i.is_positive() { i.area() } else { 0.0 } }).sum() };
                let best = tries.iter().map(|&(q, al)| (al.anchor_size(q, size).expand(2.0), q, al)).min_by(|a, b| hits(a.0).total_cmp(&hits(b.0))).unwrap();
                placed.push(best.0);
                let rr = best.2.anchor_size(best.1, size);
                let (left, mid_x) = (rr.left(), rr.center().x);
                let al_x = |w: f32| match best.2.x() {
                    egui::Align::Min => left,
                    egui::Align::Center => mid_x - w / 2.0,
                    egui::Align::Max => rr.right() - w,
                };
                bf(egui::pos2(al_x(crate::blockfont::measure(text, 2.0).x), rr.top()), egui::Align2::LEFT_TOP, text, 2.0, *col);
                if let Some((t, c2)) = sub {
                    bf(egui::pos2(al_x(crate::blockfont::measure(t, 2.0).x), rr.top() + line), egui::Align2::LEFT_TOP, t, 2.0, *c2);
                }
            }
            // The frame: the title, the controls, the prize.
            bf(screen.left_top() + egui::vec2(24.0, 20.0), egui::Align2::LEFT_TOP, "UPGRADE TREE", 4.0, egui::Color32::from_gray(215));
            bf(screen.left_top() + egui::vec2(24.0, 58.0), egui::Align2::LEFT_TOP, "L-CLICK +10%   R-CLICK -10%   SWARM EVEN   DRAG   WHEEL   HOME   TAB BACK", 2.0, egui::Color32::from_gray(110));
            if let Some(pz) = &prize {
                let s = match pz.harvested_at {
                    Some(_) => format!("{} HARVESTED", pz.name.to_uppercase()),
                    None => format!("{} {:.0}%", pz.name.to_uppercase(), 100.0 * (1.0 - pz.left as f64 / pz.total.max(1) as f64)),
                };
                bf(screen.right_top() + egui::vec2(-24.0, 20.0), egui::Align2::RIGHT_TOP, &s, 3.0, egui::Color32::from_rgb(190, 190, 205));
            }
            // A card for what is under the pointer.
            if let (Some(k), Some(q)) = (hovered, pointer) {
                let (title, col, rows) = card(k, &branches, total_w);
                let px = 2.0;
                let lh = 9.0 * px;
                let w = rows.iter().map(|r| crate::blockfont::measure(r, px).x).fold(crate::blockfont::measure(&title, 3.0).x, f32::max);
                let h = 7.0 * 3.0 + 10.0 + rows.len() as f32 * lh;
                let size = egui::vec2(w + 2.0 * 14.0, h + 2.0 * 12.0);
                let mut at_p = q + egui::vec2(18.0, 18.0);
                at_p.x = at_p.x.min(screen.right() - size.x - 8.0);
                at_p.y = at_p.y.min(screen.bottom() - size.y - 8.0);
                let rect = egui::Rect::from_min_size(snap(at_p), size);
                painter.rect_filled(rect, 0.0, egui::Color32::from_rgb(8, 9, 12));
                for (e, t) in [(rect.min, egui::vec2(size.x, B)), (rect.min + egui::vec2(0.0, size.y - B), egui::vec2(size.x, B)), (rect.min, egui::vec2(B, size.y)), (rect.min + egui::vec2(size.x - B, 0.0), egui::vec2(B, size.y))] {
                    painter.rect_filled(egui::Rect::from_min_size(e, t), 0.0, col);
                }
                // (The machines' corner cut, top right.)
                painter.rect_filled(egui::Rect::from_min_size(rect.right_top() + egui::vec2(-2.0 * B, 0.0), egui::vec2(2.0 * B, 2.0 * B)), 0.0, egui::Color32::from_rgb(3, 4, 6));
                bf(rect.min + egui::vec2(14.0, 12.0), egui::Align2::LEFT_TOP, &title, 3.0, col);
                for (i, r) in rows.iter().enumerate() {
                    bf(rect.min + egui::vec2(14.0, 12.0 + 21.0 + 10.0 + i as f32 * lh), egui::Align2::LEFT_TOP, r, px, egui::Color32::from_gray(if i == 0 { 220 } else { 150 }));
                }
            }
            resp
        })
        .inner;
    // Panning and zooming, as in the game: a drag with either button moves the web, the wheel
    // zooms about the pointer. (A drag is never also a click.)
    if resp.dragged() {
        page.pan += resp.drag_delta();
    }
    if resp.hovered() {
        let wheel = ctx.input(|i| i.smooth_scroll_delta.y);
        if wheel.abs() > 0.0 {
            let z0 = page.zoom;
            let z1 = (z0 * (wheel * 0.0025).exp()).clamp(0.35, 2.5);
            if let Some(q) = resp.hover_pos() {
                // (The point under the pointer stays under it.)
                let c = screen.center() + page.pan;
                let w = (q - c) / z0;
                page.pan = q - screen.center() - w * z1;
            }
            page.zoom = z1;
        }
    }
    // Clicks (Benjamin, 22 Dec: "I imagine it working like energy distribution in Elite
    // Dangerous"; "for now, it's in 10 percent chunks"): a drone node gains a step, from whichever
    // other holds most; right click gives one back, to whichever holds least; the swarm shares
    // them evenly. Always `steps` steps in all (10: 100%).
    let hit = |q: egui::Pos2| -> Option<Key> {
        page.nodes.iter().filter(|n| matches!(n.key, Key::Centre | Key::Branch(_))).find(|n| (mid + n.p * zoom - q).length() < shape(n.key).0 + 14.0).map(|n| n.key)
    };
    let mut w: Vec<f64> = branches.iter().map(|b| b.weight).collect();
    let mut changed = false;
    if let Some(q) = resp.interact_pointer_pos() {
        let target = hit(q);
        if resp.clicked() {
            match target {
                Some(Key::Centre) => {
                    w = even(w.len(), pips).into_iter().map(|x| x as f64).collect();
                    changed = true;
                }
                Some(Key::Branch(b)) => {
                    w = step_up(&to_steps(&w, pips), b).into_iter().map(|x| x as f64).collect();
                    changed = true;
                }
                _ => {}
            }
        } else if resp.secondary_clicked()
            && let Some(Key::Branch(b)) = target
        {
            w = step_down(&to_steps(&w, pips), b).into_iter().map(|x| x as f64).collect();
            changed = true;
        }
    }
    // The AUTO switch, top right.
    {
        let k = screen.height() / 1080.0;
        let on = AUTO.load(std::sync::atomic::Ordering::Relaxed);
        let rect = egui::Rect::from_min_size(egui::pos2(screen.max.x - 210.0 * k, screen.min.y + 18.0 * k), egui::vec2(186.0 * k, 36.0 * k));
        let r = egui::Area::new(egui::Id::new("tree-auto"))
            .order(egui::Order::Foreground)
            .fixed_pos(rect.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(rect.size(), egui::Sense::click());
                let col = if on { egui::Color32::from_rgb(150, 205, 255) } else { egui::Color32::from_rgb(150, 144, 132) };
                crate::blockfont::text(ui.painter(), rect.center(), egui::Align2::CENTER_CENTER, if on { "AUTO ON" } else { "AUTO OFF" }, 20.0 * k, col, Some(egui::Color32::from_rgb(2, 3, 4)));
                resp.on_hover_text(if on { "THE SWARM SETS ITS OWN PRIORITIES" } else { "LET THE SWARM SET ITS PRIORITIES" })
            })
            .inner;
        if r.clicked() {
            AUTO.store(!on, std::sync::atomic::Ordering::Relaxed);
            run.0.control.lock().auto_research = Some(!on);
        }
    }
    if changed && AUTO.swap(false, std::sync::atomic::Ordering::Relaxed) {
        run.0.control.lock().auto_research = Some(false);
    }
    if changed {
        let mut a = [0.0; 8];
        for (i, v) in w.iter().enumerate().take(8) {
            a[i] = *v;
        }
        run.0.control.lock().weights = Some((a, w.len().min(8)));
        // (A click nudges its node, so the web answers it.)
        if let Some(q) = resp.interact_pointer_pos()
            && let Some(k) = hit(q)
            && let Some(i) = page.find(k)
        {
            let p = page.nodes[i].p;
            page.nodes[i].v += if p.length() > 1.0 { p.normalized() * 160.0 } else { egui::Vec2::ZERO };
        }
    }
    Ok(())
}

/// The weights as whole steps of `steps` (largest remainders first, summing to `steps`).
fn to_steps(w: &[f64], steps: u32) -> Vec<u32> {
    let n = w.len();
    let sum: f64 = w.iter().sum();
    if n == 0 {
        return Vec::new();
    }
    if sum <= 0.0 {
        return even(n, steps);
    }
    let exact: Vec<f64> = w.iter().map(|x| x / sum * steps as f64).collect();
    let mut out: Vec<u32> = exact.iter().map(|x| x.floor() as u32).collect();
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())).then(a.cmp(&b)));
    let mut left = steps - out.iter().sum::<u32>();
    for i in order {
        if left == 0 {
            break;
        }
        out[i] += 1;
        left -= 1;
    }
    out
}

/// The steps shared as evenly as they go (the first branches take any left over).
fn even(n: usize, steps: u32) -> Vec<u32> {
    (0..n).map(|i| steps / n as u32 + (i < (steps as usize % n)) as u32).collect()
}

/// A step more for branch b (Benjamin, 22 Dec: "in 10 percent chunks"), taken from whichever other
/// holds most (the first of them on a tie); none if it holds them all.
fn step_up(s: &[u32], b: usize) -> Vec<u32> {
    let mut s = s.to_vec();
    if let Some(k) = (0..s.len()).filter(|&i| i != b && s[i] > 0).max_by(|&x, &y| s[x].cmp(&s[y]).then(y.cmp(&x))) {
        s[k] -= 1;
        s[b] += 1;
    }
    s
}

/// A step less for branch b, given to whichever other holds least (the first of them on a tie).
fn step_down(s: &[u32], b: usize) -> Vec<u32> {
    let mut s = s.to_vec();
    if s[b] > 0
        && let Some(k) = (0..s.len()).filter(|&i| i != b).min_by(|&x, &y| s[x].cmp(&s[y]).then(x.cmp(&y)))
    {
        s[b] -= 1;
        s[k] += 1;
    }
    s
}

/// A disc of blocks filled from the bottom to `level` (0..1) in `full`, the rest `empty`, in
/// `steps` bands (each band's top row in `seam`, as the pips of a power distributor).
fn tank(painter: &egui::Painter, c: egui::Pos2, r: f32, level: f32, steps: u32, full: egui::Color32, empty: egui::Color32, seam: egui::Color32) {
    let c = snap(c);
    let n = (r / B).ceil() as i32;
    let rows = 2 * n + 1;
    let lit = (level.clamp(0.0, 1.0) * steps as f32).round() as i32;
    for j in -n..=n {
        // (Its row from the bottom, and the band that row is in.)
        let from_bottom = n - j;
        let band = (from_bottom * steps as i32) / rows;
        let band_top = ((band + 1) * rows + steps as i32 - 1) / steps as i32 - 1 == from_bottom;
        for i in -n..=n {
            let (x, y) = (i as f32 * B, j as f32 * B);
            if x * x + y * y <= r * r {
                let col = if band < lit { if band_top && band + 1 < lit { seam } else { full } } else { empty };
                painter.rect_filled(egui::Rect::from_min_size(egui::pos2(c.x + x - B / 2.0, c.y + y - B / 2.0), egui::vec2(B, B)), 0.0, col);
            }
        }
    }
}

/// What a node's card says: its title, colour, and lines (in the game's voice: short, no sentences).
fn card(k: Key, branches: &[BranchView], total_w: f64) -> (String, egui::Color32, Vec<String>) {
    let kg = |x: f64| if x >= 1000.0 { format!("{:.1} T", x / 1000.0) } else { format!("{x:.0} KG") };
    match k {
        Key::Centre => ("SWARM".into(), egui::Color32::from_rgb(110, 225, 200), vec!["CLICK  EVEN SHARES".into(), format!("{} BRANCHES", branches.len())]),
        Key::Branch(b) => {
            let br = &branches[b];
            let share = br.weight / total_w.max(1e-9) * 100.0;
            (br.name.to_uppercase(), rgb(colour(b), 1.1), vec![format!("SHARE  {share:.0}%"), format!("LEVELS  {}/{}", br.done, br.total), "L-CLICK  +10%".into(), "R-CLICK  -10%".into()])
        }
        Key::Line(b, l) => {
            let ln = &branches[b].lines[l];
            let mut rows = vec![format!("LEVEL  {}/{}", ln.done.len(), ln.total)];
            rows.extend(ln.done.iter().map(|(n, _)| format!("+ {n}")));
            (ln.name.to_uppercase(), rgb(colour(b), 1.1), rows)
        }
        Key::Done(b, l, i) => {
            let (n, d) = branches[b].lines[l].done.get(i).cloned().unwrap_or_default();
            (n.to_uppercase(), rgb(colour(b), 1.1), vec![d, "DONE".into()])
        }
        Key::Current(b, l) => {
            let Some(nx) = branches[b].lines[l].next.clone() else { return (String::new(), egui::Color32::GRAY, Vec::new()) };
            let paid = nx.paid_kg.min(nx.paid_e) * 100.0;
            let state = if nx.applies { format!("PAID  {paid:.0}%") } else { "IDLE  NOTHING TO FIT YET".into() };
            (nx.name.to_uppercase(), rgb(colour(b), 1.1), vec![nx.does.clone(), state, format!("COST  {}  {}", kg(nx.kg), crate::power::energy(nx.e))])
        }
        Key::Next(b, l) => {
            let ln = &branches[b].lines[l];
            (ln.after.clone().unwrap_or_default().to_uppercase(), egui::Color32::from_gray(110), vec![ln.after_does.clone().unwrap_or_default(), "LOCKED".into(), format!("AFTER {}", ln.next.as_ref().map_or(String::new(), |x| x.name.to_uppercase()))])
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{even, step_down, step_up, to_steps};

    #[test]
    fn shares_move_in_tenths() {
        // Even in tenths: four branches, 30/30/20/20.
        let e = even(4, 10);
        assert_eq!(e, vec![3, 3, 2, 2]);
        // A click: one more for it, from whichever other holds most.
        let a = step_up(&e, 3);
        assert_eq!(a, vec![2, 3, 2, 3]);
        assert_eq!(a.iter().sum::<u32>(), 10);
        // A right click: one back, to whichever other holds least.
        let b = step_down(&a, 1);
        assert_eq!(b, vec![3, 2, 2, 3]);
        // Up to all ten, never past; down to none, never under.
        let mut c = e.clone();
        for _ in 0..20 {
            c = step_up(&c, 0);
        }
        assert_eq!(c, vec![10, 0, 0, 0]);
        let mut d = e.clone();
        for _ in 0..20 {
            d = step_down(&d, 2);
        }
        assert_eq!(d[2], 0);
        assert_eq!(d.iter().sum::<u32>(), 10);
        // A plan's weights (3, 0, 1, 3) to tenths: 43%, 0, 14%, 43% rounds to 4, 0, 2, 4.
        assert_eq!(to_steps(&[3.0, 0.0, 1.0, 3.0], 10), vec![4, 0, 2, 4]);
        assert_eq!(to_steps(&[0.0; 4], 10), vec![3, 3, 2, 2]);
    }
}
