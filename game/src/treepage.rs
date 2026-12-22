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
use bevy::prelude::*;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use dft_sim::swarm::BranchView;

pub struct TreePagePlugin;

impl Plugin for TreePagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<TreePage>().add_systems(EguiPrimaryContextPass, tree_page);
    }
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
        Key::Branch(_) => (20.0, 200.0),
        Key::Line(..) => (12.0, 100.0),
        Key::Done(..) => (6.0, 34.0),
        Key::Current(..) => (12.0, 56.0),
        Key::Next(..) => (8.0, 46.0),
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
    let (branches, done_n, prize) = {
        let out = run.0.out.lock();
        (out.stats.research.clone(), out.stats.research.iter().map(|b| b.done).sum::<usize>(), out.stats.prize.clone())
    };
    if branches.is_empty() {
        page.open = false;
        return Ok(());
    }
    if !page.forced {
        page.forced = true;
        page.open = std::env::var_os("DFT_TREE_PAGE").is_some();
    }
    let typing = ctx.egui_wants_keyboard_input();
    if !typing && keys.just_pressed(KeyCode::Tab) {
        page.open = !page.open;
        if page.open {
            page.born = ctx.input(|i| i.time);
        }
    }
    if keys.just_pressed(KeyCode::Escape) {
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
        }
        for (i, node) in page.nodes.iter_mut().enumerate() {
            if node.key == Key::Centre {
                node.p = egui::Vec2::ZERO;
                node.v = egui::Vec2::ZERO;
                continue;
            }
            node.v += f[i] * h;
            node.v *= (-2.6 * h).exp();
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
            let font = |s: f32| egui::FontId::proportional(s);
            let pointer = resp.hover_pos();
            for node in &page.nodes {
                let Some(p) = at(node.key) else { continue };
                let (r, _) = shape(node.key);
                match node.key {
                    Key::Centre => {
                        disc(&painter, p, r, egui::Color32::from_rgb(110, 225, 200));
                        disc(&painter, p, r * 0.55, egui::Color32::from_rgb(20, 40, 38));
                        painter.text(p + egui::vec2(0.0, r + 10.0), egui::Align2::CENTER_TOP, "SWARM", font(15.0), egui::Color32::from_rgb(150, 235, 215));
                        painter.text(p + egui::vec2(0.0, r + 28.0), egui::Align2::CENTER_TOP, "click: even weights", font(11.0), egui::Color32::from_gray(120));
                    }
                    Key::Branch(b) => {
                        let br = &branches[b];
                        let c = colour(b);
                        let grow = r + (br.weight as f32 * 2.0).min(12.0);
                        disc(&painter, p, grow, rgb(c, 0.9));
                        disc(&painter, p, grow - 2.0 * B, rgb(c, 0.25));
                        ring(&painter, p, grow + 2.0 * B, br.done as f32 / br.total.max(1) as f32, rgb(c, 1.2), rgb(c, 0.2));
                        let share = if total_w > 0.0 { br.share * 100.0 } else { 0.0 };
                        painter.text(p, egui::Align2::CENTER_CENTER, format!("{:.0}", br.weight), font(15.0), egui::Color32::WHITE);
                        painter.text(p + egui::vec2(0.0, grow + 3.0 * B), egui::Align2::CENTER_TOP, br.name.to_uppercase(), font(15.0), rgb(c, 1.1));
                        painter.text(p + egui::vec2(0.0, grow + 3.0 * B + 18.0), egui::Align2::CENTER_TOP, format!("{share:.0}% of research  ·  {}/{}", br.done, br.total), font(11.0), egui::Color32::from_gray(150));
                    }
                    Key::Line(b, l) => {
                        let ln = &branches[b].lines[l];
                        let c = colour(b);
                        disc(&painter, p, r, rgb(c, 0.6));
                        disc(&painter, p, r - B, rgb(c, 0.18));
                        painter.text(p + egui::vec2(r + 6.0, 0.0), egui::Align2::LEFT_CENTER, format!("{}  {}/{}", ln.name, ln.done.len(), ln.total), font(12.0), rgb(c, 1.0));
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
                        let hover = pointer.is_some_and(|q| (q - p).length() < r + 8.0);
                        painter.text(p + egui::vec2(r + 6.0, -7.0), egui::Align2::LEFT_CENTER, &nx.name, font(12.0), rgb(c, lit * 1.1));
                        let sub = if nx.applies { format!("{}  {:.0}%", nx.does, paid * 100.0) } else { format!("{}  (waits: nothing to do it to yet)", nx.does) };
                        if hover || nx.applies {
                            painter.text(p + egui::vec2(r + 6.0, 8.0), egui::Align2::LEFT_CENTER, sub, font(10.5), egui::Color32::from_gray(if hover { 200 } else { 130 }));
                        }
                    }
                    Key::Next(b, l) => {
                        let ln = &branches[b].lines[l];
                        ring(&painter, p, r, 0.0, egui::Color32::from_gray(80), egui::Color32::from_gray(60));
                        if let Some(name) = &ln.after {
                            painter.text(p + egui::vec2(r + 6.0, 0.0), egui::Align2::LEFT_CENTER, name, font(10.5), egui::Color32::from_gray(80));
                        }
                        let _ = b;
                    }
                }
            }
            // Its frame: what it is and how to work it, and the prize.
            painter.text(screen.left_top() + egui::vec2(24.0, 20.0), egui::Align2::LEFT_TOP, "UPGRADE TREE", font(20.0), egui::Color32::from_gray(210));
            painter.text(screen.left_top() + egui::vec2(24.0, 46.0), egui::Align2::LEFT_TOP, "Click a drone node to give it more research, right click for less; the centre shares it evenly.  Drag to move, the wheel zooms, Home centres.  Tab or Esc: back to the swarm.", font(12.0), egui::Color32::from_gray(130));
            if let Some(pz) = &prize {
                let s = match pz.harvested_at {
                    Some(_) => format!("{} harvested", pz.name),
                    None => format!("{}: {:.0}% cut", pz.name, 100.0 * (1.0 - pz.left as f64 / pz.total.max(1) as f64)),
                };
                painter.text(screen.right_top() + egui::vec2(-24.0, 20.0), egui::Align2::RIGHT_TOP, s, font(14.0), egui::Color32::from_rgb(190, 190, 205));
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
    // Clicks: on a drone node, more research (less with the right button); on the centre, even.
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
                    w.iter_mut().for_each(|x| *x = 1.0);
                    changed = true;
                }
                Some(Key::Branch(b)) => {
                    w[b] = (w[b] + 1.0).min(9.0);
                    changed = true;
                }
                _ => {}
            }
        } else if resp.secondary_clicked()
            && let Some(Key::Branch(b)) = target
        {
            w[b] = (w[b] - 1.0).max(0.0);
            changed = true;
        }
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
