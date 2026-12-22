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

/// Width and height of `s` at `px` points a block (one block between glyphs; caps are 7 tall).
pub fn measure(s: &str, px: f32) -> egui::Vec2 {
    let g = glyphs();
    let w: usize = s.chars().map(|c| g.get(&c).or_else(|| g.get(&'?')).map_or(4, |x| x.w + 1)).sum();
    egui::vec2((w.saturating_sub(1)) as f32 * px, 7.0 * px)
}

/// `s` drawn at `pos` (placed by `align` over its box) in blocks `px` points across, in `col`, with
/// a shadow a block down and right in `shadow` (if any). Returns its box.
pub fn text(painter: &egui::Painter, pos: egui::Pos2, align: egui::Align2, s: &str, px: f32, col: egui::Color32, shadow: Option<egui::Color32>) -> egui::Rect {
    let size = measure(s, px);
    let r = align.anchor_size(pos, size);
    let origin = egui::pos2(r.min.x.round(), r.min.y.round());
    let g = glyphs();
    for (pass, c) in [(0, shadow), (1, Some(col))] {
        let Some(c) = c else { continue };
        let off = if pass == 0 { egui::vec2(px.max(1.0), px.max(1.0)) } else { egui::Vec2::ZERO };
        let mut x = 0.0;
        for ch in s.chars() {
            let Some(gl) = g.get(&ch).or_else(|| g.get(&'?')) else {
                x += 4.0 * px;
                continue;
            };
            // (Lower case is 5 tall, on the same baseline as the capitals' 7.)
            let top = 7 - gl.rows.len();
            for (j, row) in gl.rows.iter().enumerate() {
                let mut i = 0;
                while i < row.len() {
                    if !row[i] {
                        i += 1;
                        continue;
                    }
                    let mut k = i;
                    while k < row.len() && row[k] {
                        k += 1;
                    }
                    let min = origin + off + egui::vec2(x + i as f32 * px, (top + j) as f32 * px);
                    painter.rect_filled(egui::Rect::from_min_size(egui::pos2(min.x.round(), min.y.round()), egui::vec2(((k - i) as f32 * px).round().max(1.0), px.round().max(1.0))), 0.0, c);
                    i = k;
                }
            }
            x += (gl.w + 1) as f32 * px;
        }
    }
    r
}

/// The panels' fonts: DFT Block for every text style (the mono cut for figures in columns), at
/// sizes on its grid (7 blocks to the em: a block 2 pixels at 14) so it stays crisp. Titles the
/// same size as the rest: 21 cut the panels' titles short.
pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("dft-block".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/dft-block.ttf"))));
    fonts.font_data.insert("dft-block-mono".into(), std::sync::Arc::new(egui::FontData::from_static(include_bytes!("../assets/fonts/dft-block-mono.ttf"))));
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "dft-block".into());
    fonts.families.entry(egui::FontFamily::Monospace).or_default().insert(0, "dft-block-mono".into());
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
