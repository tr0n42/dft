//! The home base's overlay (Benjamin, 23 Dec 2026: "it's a glorified menu pretty much, but it
//! should reflect a growing machine megacity"; then "The home base needs to be a swarm itself").
//! The scene itself is drawn in the world by homeworld.rs (the master swarm and its five
//! complexes, from the game's own machine painters); this is what goes over it: the hover and the
//! clicks on each complex, the status line, the one line naming what is under the pointer, and the
//! Archive's statistics scrolling by as holograms between its spires. Plus the trip's helpers:
//! where its picture sits, and the target's body at the trip out's end.
use crate::campaign::{Campaign, Page};
use bevy::prelude::*;
use bevy_egui::egui::{self, Color32, Rect, pos2, vec2};

pub struct HomePlugin;

impl Plugin for HomePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<HomeArt>();
    }
}

/// The trip's picture in blocks.
pub const CW: usize = 480;
pub const CH: usize = 270;

/// The five complexes (the enum keeps the first names; what each is called is `name`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Work {
    Forge,
    Hoard,
    Archive,
    Wheel,
    Survey,
}

impl Work {
    pub fn page(self) -> Page {
        match self {
            Work::Forge => Page::Forge,
            Work::Hoard => Page::Hoard,
            Work::Archive => Page::Archive,
            Work::Wheel => Page::Wheel,
            Work::Survey => Page::Survey,
        }
    }

    /// What each is called (Benjamin, 23 Dec).
    pub fn name(self) -> &'static str {
        match self {
            Work::Forge => "STELLAR FORGE",
            Work::Hoard => "HOARD",
            Work::Archive => "ARCHIVE",
            Work::Wheel => "EVOLUTIONARY ACCELERATOR",
            Work::Survey => "GATEWAY",
        }
    }
}

/// What the home screens keep between frames.
#[derive(Resource, Default)]
pub struct HomeArt {
    pub trip_px: Vec<u8>,
    pub trip_tex: Option<egui::TextureHandle>,
    pub hover: Option<Work>,
    mats: Option<dft_sim::materials::MaterialTable>,
    arrival_tex: Option<egui::TextureHandle>,
    /// Page textures (thumbnails, by key).
    pub thumbs: std::collections::HashMap<String, egui::TextureHandle>,
    /// The trip's picture was last made for this (its parameters): unchanged, it is not made again.
    pub trip_key: Option<u64>,
    /// The homecoming: when it began (real s), the haul's colours and mass.
    pub beat: Option<f64>,
    pub beat_mix: Vec<[u8; 3]>,
    pub beat_haul: f64,
    /// The target's body for the trip out's end, and its picture at the block size last drawn.
    arrival_planet: Option<std::sync::Arc<dft_sim::planet::Planet>>,
    arrival_n: usize,
    /// The Gateway's star map (starmap.rs).
    pub map: crate::starmap::MapState,
    /// The Hoard's open tab (0 elements, 1 materials, 2 brought home) and its catalogue's scroll.
    /// The Forge's web of ideas (ideas.rs).
    pub ideas: crate::ideas::IdeasState,
    pub hoard_tab: u8,
    pub hoard_scroll: f32,
}

/// How long the homecoming takes (s): the swarm streaming back into the master swarm.
pub const BEAT_S: f64 = 4.2;

impl HomeArt {
    pub fn mats(&mut self) -> &dft_sim::materials::MaterialTable {
        if self.mats.is_none() {
            self.mats = dft_sim::materials::MaterialTable::load(&crate::data_dir().join("materials.toml").to_string_lossy()).ok();
        }
        self.mats.as_ref().expect("materials.toml")
    }

    /// A material's colour, by name.
    pub fn colour(&mut self, name: &str) -> [u8; 3] {
        let m = self.mats();
        m.id(name).map(|i| m.get(i).colour).unwrap_or([110, 100, 90])
    }
}

fn lum(c: [u8; 3]) -> f64 {
    0.2126 * c[0] as f64 + 0.7152 * c[1] as f64 + 0.0722 * c[2] as f64
}

/// Where the trip's picture sits on screen, and its block size: a whole number of pixels, so every
/// block is the same size (the art critic, 23 Dec).
pub fn placement(screen: Rect) -> (Rect, f32) {
    let px = (screen.width() / CW as f32).max(screen.height() / CH as f32).ceil().max(1.0);
    (Rect::from_center_size(screen.center(), vec2(CW as f32 * px, CH as f32 * px)), px)
}

/// Whether anything at the Forge can be bought: how many.
pub fn affordable(c: &Campaign) -> usize {
    let spec = c.spec();
    spec.upgrade.iter().filter(|u| c.master.cost(spec, &u.key).is_some_and(|(kg, cores)| kg <= c.master.mass_kg() && cores <= c.master.core_value)).count()
}

/// Text in the game's font, sized to the window: `size` points at 1080 high.
pub fn say(painter: &egui::Painter, pos: egui::Pos2, align: egui::Align2, s: &str, size: f32, col: Color32) -> Rect {
    let k = painter.ctx().content_rect().height() / 1080.0;
    painter.text(pos, align, s, egui::FontId::proportional((size * k).max(9.0)), col)
}

/// Over the home scene: hover and clicks on its complexes, the status, the Archive's holograms.
pub fn city(ctx: &egui::Context, c: &mut Campaign, art: &mut HomeArt, layout: &crate::homeworld::HomeLayout, now: f64) {
    let screen = ctx.content_rect();
    let can = affordable(c);
    let mut clicked = None;
    egui::Area::new(egui::Id::new("home-city")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let resp = ui.allocate_rect(screen, egui::Sense::click());
        let painter = ui.painter();
        let over = resp.hover_pos().and_then(|p| layout.works.iter().find(|(_, r)| r.contains(p)).map(|w| w.0));
        art.hover = over;
        if resp.clicked()
            && let Some(w) = over
        {
            clicked = Some(w);
        }
        let k = screen.height() / 1080.0;
        let ink = Color32::from_rgb(214, 206, 188);
        let dim = Color32::from_rgb(150, 144, 132);
        let m = &c.master;
        let (y, d, hr) = m.date();
        say(painter, pos2(screen.min.x + 24.0 * k, screen.min.y + 20.0 * k), egui::Align2::LEFT_TOP, &format!("MASTER SWARM  {}     CORES {:.0}     {y}.{d:03}  {hr:02}H", crate::travel::mass(m.city_kg()), m.core_value), 20.0, dim);
        // The home AI's switch (Benjamin, 31 Dec 2026: the CPU playing while the player watches):
        // on, the swarm buys at the Forge and picks its prey itself; with the run tree's AUTO, cruise.
        let auto_at = pos2(screen.max.x - 24.0 * k, screen.min.y + 20.0 * k);
        let auto_rect = say(painter, auto_at, egui::Align2::RIGHT_TOP, if c.auto { "AUTO ON" } else { "AUTO OFF" }, 20.0, if c.auto { Color32::from_rgb(150, 205, 255) } else { dim });
        if let Some(p) = resp.hover_pos()
            && auto_rect.expand(6.0 * k).contains(p)
        {
            art.hover = None;
            say(painter, pos2(auto_rect.max.x, auto_rect.max.y + 6.0 * k), egui::Align2::RIGHT_TOP, if c.auto { "THE SWARM PICKS ITS PREY AND BUYS AT THE FORGE" } else { "LET THE SWARM PICK ITS PREY AND BUY AT THE FORGE" }, 14.0, dim);
            if resp.clicked() {
                clicked = None;
                c.auto = !c.auto;
            }
        }
        // The Archive's holograms: statistics scrolling by like a ticker, three lines.
        if let Some(band) = layout.archive {
            let rows: Vec<String> = m.stats().into_iter().flat_map(|(_, r)| r.into_iter().map(|(a, b)| format!("{a} {b}"))).collect();
            if !rows.is_empty() {
                let painter = painter.with_clip_rect(band);
                let ion = crate::energy_art::ION.0;
                for line in 0..2 {
                    let text: String = rows.iter().cycle().skip(line * 7).take(10).cloned().collect::<Vec<_>>().join("   ·   ");
                    let size = 13.0;
                    let speed = (40.0 + 14.0 * line as f32) * k;
                    let w = painter.ctx().fonts_mut(|f| f.layout_no_wrap(text.clone(), egui::FontId::proportional(size * k), Color32::WHITE).size().x).max(1.0) + 60.0 * k;
                    let x0 = band.min.x - ((now as f32 * speed) % w);
                    // Letter by letter, in ION steps (art critic, 23 Dec: a step, not a scaled
                    // colour), dimmer toward the band's ends and gone past them, never cut through a
                    // letter; a step under the Forge's star, which keeps the brightest light.
                    let font = egui::FontId::proportional((size * k).max(9.0));
                    let yy = band.min.y + band.height() * (0.25 + 0.4 * line as f32);
                    let em = size * k * 0.6;
                    let mut x;
                    let chars: Vec<char> = text.chars().collect();
                    'reps: for rep in 0..3 {
                        // (Each copy one ticker-width on: the scroll wraps without a jump.)
                        x = x0 + rep as f32 * w;
                        for ch in chars.iter() {
                            let cw = painter.ctx().fonts_mut(|f| f.glyph_width(&font, *ch));
                            if x > band.max.x {
                                break 'reps;
                            }
                            let edge = (x - band.min.x).min(band.max.x - (x + cw));
                            if edge >= 0.0 && *ch != ' ' {
                                let step = if edge < em { 5 } else if edge < em * 2.0 { 4 } else { 3 };
                                let c = ion[step.min(ion.len() - 1)];
                                let col = Color32::from_rgb((c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8);
                                painter.text(pos2(x, yy), egui::Align2::LEFT_TOP, ch, font.clone(), col);
                            }
                            x += cw;
                        }
                    }
                }
            }
        }
        let line = match over {
            Some(Work::Forge) => format!("{}   {can} READY", Work::Forge.name()),
            Some(Work::Hoard) => format!("{}   {}", Work::Hoard.name(), crate::travel::mass(m.mass_kg())),
            Some(Work::Archive) => format!("{}   {} EXPEDITIONS", Work::Archive.name(), m.run.len()),
            Some(Work::Wheel) => format!("{}   {} MUTATIONS", Work::Wheel.name(), m.luck),
            Some(Work::Survey) => format!("{}   NEXT MEAL", Work::Survey.name()),
            None => String::new(),
        };
        if line.is_empty() {
            say(painter, pos2(screen.min.x + 24.0 * k, screen.max.y - 20.0 * k), egui::Align2::LEFT_BOTTOM, "HOVER A COMPLEX", 15.0, Color32::from_rgb(110, 106, 100));
        } else {
            say(painter, pos2(screen.min.x + 24.0 * k, screen.max.y - 20.0 * k), egui::Align2::LEFT_BOTTOM, &line, 26.0, ink);
        }
        if let Some(msg) = &c.msg {
            say(painter, pos2(screen.center().x, screen.max.y - 20.0 * k), egui::Align2::CENTER_BOTTOM, msg, 16.0, Color32::from_rgb(220, 140, 90));
        }
        if c.sample {
            say(painter, pos2(screen.max.x - 24.0 * k, screen.min.y + 20.0 * k), egui::Align2::RIGHT_TOP, "SAMPLE BOOK", 16.0, Color32::from_rgb(220, 140, 90));
        }
    });
    if let Some(w) = clicked {
        c.page = w.page();
        art.hover = None;
    }
}

/// The trip home's end: the home scene comes in under the trip's picture (homeworld.rs shows it,
/// the trip's own wipe uncovers it); the homecoming is timed from here.
pub fn city_reveal(_ctx: &egui::Context, _c: &mut Campaign, art: &mut HomeArt, now: f64, u: f64) {
    art.hover = None;
    art.beat = Some(now + 1.2 * (1.0 - u));
}

/// The trip out's end: the target's body ahead, growing out of the knot to the size it will have in
/// the world, drawn afresh at the trip's block size as it grows (no rescaled picture), darkening to
/// the uncharted body the world opens on.
pub fn target_arrival(painter: &egui::Painter, art: &mut HomeArt, rect: Rect, px: f32, el: f64, dur: f64) {
    let Some(planet) = art.arrival_planet.clone() else { return };
    let u = ((el - (dur - 2.6)) / 2.0).clamp(0.0, 1.0) as f32;
    if u <= 0.0 {
        return;
    }
    // (The world opens with the whole body in view: about 70% of the screen's height.)
    let n = ((CH as f32 * (0.03 + 0.67 * u * u)).round() as usize).max(2);
    if art.arrival_n != n || art.arrival_tex.is_none() {
        let rgb = dft_sim::render::whole(&planet, n as u32);
        let mut rgba = vec![0u8; n * n * 4];
        for i in 0..n * n {
            let c = [rgb[i * 3], rgb[i * 3 + 1], rgb[i * 3 + 2]];
            let space = lum(c) < 14.0;
            rgba[i * 4..i * 4 + 4].copy_from_slice(&[c[0], c[1], c[2], if space { 0 } else { 255 }]);
        }
        let img = egui::ColorImage::from_rgba_unmultiplied([n, n], &rgba);
        match &mut art.arrival_tex {
            Some(t) => t.set(img, egui::TextureOptions::NEAREST),
            None => art.arrival_tex = Some(painter.ctx().load_texture("home-arrival", img, egui::TextureOptions::NEAREST)),
        }
        art.arrival_n = n;
    }
    let size = n as f32 * px;
    let c = pos2(rect.min.x + (rect.width() * 0.5 + (rect.width() * 0.1) * (1.0 - u)).round(), rect.min.y + (rect.height() * (0.5 - 0.05 * (1.0 - u))).round());
    // Darkening over its last stretch to the unlit body the world shows first.
    let dark = 1.0 - 0.8 * ((u - 0.7) / 0.3).clamp(0.0, 1.0);
    let tint = Color32::from_gray((255.0 * dark) as u8);
    if let Some(t) = &art.arrival_tex {
        painter.image(t.id(), Rect::from_center_size(c, vec2(size, size)), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
    }
}

impl HomeArt {
    /// The target's body for the trip out's end.
    pub fn set_arrival(&mut self, planet: &std::sync::Arc<dft_sim::planet::Planet>) {
        self.arrival_planet = Some(planet.clone());
        self.arrival_n = 0;
        self.arrival_tex = None;
    }
}
