//! DFT Block, the game's own font (Benjamin, 22 Dec 2026: "I want a dedicated font theme"),
//! drawn block by block: each glyph of data/blockfont.txt a set of squares, snapped to whole
//! pixels, so text sits in the same chunky world as everything else on the page. The same glyphs
//! become game/assets/fonts/dft-block*.ttf (tools/blockfont_ttf.py) for every egui panel:
//! `install` makes them the panels' fonts.
use bevy_egui::egui;
use std::collections::HashMap;
use std::sync::OnceLock;

struct Glyph {
    w: usize,
    #[allow(dead_code)]
    rows: Vec<Vec<bool>>,
}

fn glyphs() -> &'static HashMap<char, Glyph> {
    static G: OnceLock<HashMap<char, Glyph>> = OnceLock::new();
    G.get_or_init(|| {
        let mut m = HashMap::new();
        let mut cur: Option<(char, Vec<Vec<bool>>)> = None;
        for line in include_str!("../../data/blockfont.txt").lines() {
            if line.starts_with("# ") || line.trim().is_empty() {
                continue;
            }
            if let Some(name) = line.strip_prefix("= ") {
                if let Some((c, rows)) = cur.take() {
                    m.insert(c, Glyph { w: rows.first().map_or(0, |r| r.len()), rows });
                }
                let c = if name == "space" { ' ' } else { name.chars().next().unwrap_or('?') };
                cur = Some((c, Vec::new()));
            } else if let Some((_, rows)) = cur.as_mut() {
                rows.push(line.chars().map(|ch| ch == '#').collect());
            }
        }
        if let Some((c, rows)) = cur.take() {
            m.insert(c, Glyph { w: rows.first().map_or(0, |r| r.len()), rows });
        }
        m
    })
}

/// Text drawn with `px` is set this much smaller than the old block size, in the soft cut (Benjamin,
/// 23 Dec: "it's way too blocky right now").
pub const SOFT_K: f32 = 0.78;

/// Width and height of `s` at `px` points a block (one block between glyphs; caps are 7 tall), as
/// `text` sets it.
pub fn measure(s: &str, px: f32) -> egui::Vec2 {
    let g = glyphs();
    let w: usize = s.chars().map(|c| g.get(&c).or_else(|| g.get(&'?')).map_or(4, |x| x.w + 1)).sum();
    egui::vec2((w.saturating_sub(1)) as f32 * px * SOFT_K, 7.0 * px * SOFT_K)
}

/// `s` at `pos` (placed by `align` over its box), sized as `px` points a block of the old block
/// font, in `col`, with a shadow down and right in `shadow` (if any). Set in the soft cut of DFT
/// Block (game/assets/fonts/dft-block-soft.ttf: the same letters, corners cut), smooth at any size.
/// Returns its box.
pub fn text(painter: &egui::Painter, pos: egui::Pos2, align: egui::Align2, s: &str, px: f32, col: egui::Color32, shadow: Option<egui::Color32>) -> egui::Rect {
    let size = measure(s, px);
    let r = align.anchor_size(pos, size);
    let font = egui::FontId::proportional(7.0 * px * SOFT_K);
    if let Some(sh) = shadow {
        let off = (px * SOFT_K * 0.6).max(1.0);
        painter.text(r.min + egui::vec2(off, off), egui::Align2::LEFT_TOP, s, font.clone(), sh);
    }
    painter.text(r.min, egui::Align2::LEFT_TOP, s, font, col);
    r
}

/// The size panel text takes in this window: 14 points at 1080 high, between 12 and 22.
pub fn panel_size(ctx: &egui::Context) -> f32 {
    (14.0 * ctx.content_rect().height() / 1080.0).clamp(12.0, 22.0).round()
}

/// Panel text sized to the window (`panel_size`), set again when the window's size changes it.
pub fn fit(ctx: &egui::Context) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static LAST: AtomicU32 = AtomicU32::new(0);
    let size = panel_size(ctx);
    if LAST.swap(size.to_bits(), Ordering::Relaxed) == size.to_bits() {
        return;
    }
    ctx.all_styles_mut(|s| {
        use egui::{FontFamily, FontId, TextStyle};
        s.text_styles = [
            (TextStyle::Small, FontId::new((size * 0.85).round(), FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(size, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(size, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(size, FontFamily::Monospace)),
            (TextStyle::Heading, FontId::new((size * 1.3).round(), FontFamily::Proportional)),
        ]
        .into();
    });
}

/// The panels' fonts: DFT Block for every text style (the mono cut for figures in columns), at
/// sizes on its grid (7 blocks to the em: a block 2 pixels at 14) so it stays crisp. Titles the
/// same size as the rest: 21 cut the panels' titles short.
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("dft-block".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/dft-block.ttf"))));
    fonts.font_data.insert("dft-block-mono".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/dft-block-mono.ttf"))));
    fonts.font_data.insert("dft-block-soft".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/dft-block-soft.ttf"))));
    fonts.font_data.insert("dft-block-mono-soft".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/dft-block-mono-soft.ttf"))));
    // (The soft cut first: the same letters with their corners cut, smooth at text sizes.)
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "dft-block".into());
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "dft-block-soft".into());
    fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "dft-block-mono".into());
    fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "dft-block-mono-soft".into());
    ctx.set_fonts(fonts);
    ctx.all_styles_mut(|s| {
        use egui::{FontFamily, FontId, TextStyle};
        s.text_styles = [
            (TextStyle::Small, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(14.0, FontFamily::Monospace)),
            (TextStyle::Heading, FontId::new(14.0, FontFamily::Proportional)),
        ]
        .into();
    });
}
