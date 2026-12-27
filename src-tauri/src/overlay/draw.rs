//! Draws the overlay. Sizes are in logical pixels, as in the settings mock-up (`src/lib/Pill.svelte`).

use crate::settings::Wave;
use ab_glyph::{Font, FontRef, GlyphId, PxScale, ScaleFont};
use std::sync::OnceLock;
use tiny_skia::{
    Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, PremultipliedColorU8,
    Stroke, Transform,
};

pub const HISTORY: usize = 14;
const HEIGHT: f32 = 48.0;
const MAX_TEXT: f32 = 260.0;
const FONT_SIZE: f32 = 15.0;

pub struct Frame {
    pub level: f32,
    pub history: Vec<f32>,
    /// `None`: no wave, just a message.
    pub wave: Option<Wave>,
    pub text: String,
}

pub fn draw(frame: &Frame, scale: f32) -> Pixmap {
    let max = if frame.wave.is_some() {
        MAX_TEXT
    } else {
        480.0
    };
    let text = Line::fit(&frame.text, FONT_SIZE * scale, max * scale);
    let wave_width = if frame.wave.is_some() {
        12.0 + 84.0
    } else {
        0.0
    };
    let text_x = 10.0 + 30.0 + wave_width + 12.0;
    let width = if text.width > 0.0 {
        text_x + text.width / scale + 18.0
    } else {
        text_x + 6.0
    };

    let mut map = Pixmap::new(
        (width * scale).ceil() as u32,
        (HEIGHT * scale).ceil() as u32,
    )
    .expect("the overlay is not empty");
    let base = Transform::from_scale(scale, scale);
    fill(&mut map, &pill(width, HEIGHT), rgb(0x121212), base);
    mascot(
        &mut map,
        frame.level,
        base.pre_translate(10.0, 9.0).pre_scale(0.25, 0.25),
    );
    if let Some(kind) = frame.wave {
        wave(
            &mut map,
            kind,
            &frame.history,
            base.pre_translate(52.0, 12.0),
        );
    }
    text.draw(&mut map, text_x * scale, HEIGHT * scale);
    map
}

fn rgb(hex: u32) -> Color {
    Color::from_rgba8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

fn fill(map: &mut Pixmap, path: &Path, color: Color, t: Transform) {
    let mut paint = Paint::default();
    paint.set_color(color);
    map.fill_path(path, &paint, FillRule::Winding, t, None);
}

fn stroke(map: &mut Pixmap, path: &Path, color: Color, width: f32, t: Transform) {
    let mut paint = Paint::default();
    paint.set_color(color);
    let stroke = Stroke {
        width,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        ..Default::default()
    };
    map.stroke_path(path, &paint, &stroke, t, None);
}

fn pill(w: f32, h: f32) -> Path {
    let r = h / 2.0;
    let k = r * 0.5523;
    let mut p = PathBuilder::new();
    p.move_to(r, 0.0);
    p.line_to(w - r, 0.0);
    p.cubic_to(w - r + k, 0.0, w, r - k, w, r);
    p.cubic_to(w, r + k, w - r + k, h, w - r, h);
    p.line_to(r, h);
    p.cubic_to(r - k, h, 0.0, r + k, 0.0, r);
    p.cubic_to(0.0, r - k, r - k, 0.0, r, 0.0);
    p.close();
    p.finish().expect("pill outline")
}

/// The mascot on a 120×120 grid. Same shapes as in `src/lib/Mascot.svelte`.
fn mascot(map: &mut Pixmap, level: f32, t: Transform) {
    let mut p = PathBuilder::new();
    p.move_to(60.0, 8.0);
    p.cubic_to(93.0, 8.0, 113.0, 28.0, 113.0, 57.0);
    p.cubic_to(113.0, 88.0, 91.0, 107.0, 60.0, 107.0);
    p.cubic_to(51.0, 107.0, 44.0, 106.0, 37.0, 103.0);
    p.line_to(17.0, 111.0);
    p.cubic_to(13.0, 112.0, 11.0, 109.0, 12.0, 106.0);
    p.line_to(18.0, 88.0);
    p.cubic_to(11.0, 80.0, 7.0, 69.0, 7.0, 57.0);
    p.cubic_to(7.0, 28.0, 27.0, 8.0, 60.0, 8.0);
    p.close();
    fill(map, &p.finish().expect("bubble"), rgb(0x00c978), t);

    let ink = rgb(0x121212);
    for x in [44.0, 76.0] {
        fill(
            map,
            &PathBuilder::from_circle(x, 46.0, 5.5).expect("eye"),
            ink,
            t,
        );
    }

    let open = 3.0 + level * 25.0;
    let mut p = PathBuilder::new();
    p.move_to(44.0, 62.0);
    p.line_to(76.0, 62.0);
    p.cubic_to(
        76.0,
        62.0 + open * 0.62,
        70.0,
        62.0 + open,
        60.0,
        62.0 + open,
    );
    p.cubic_to(50.0, 62.0 + open, 44.0, 62.0 + open * 0.62, 44.0, 62.0);
    p.close();
    let mouth = p.finish().expect("mouth");
    fill(map, &mouth, ink, t);
    stroke(map, &mouth, ink, 3.0, t);
}

/// An 84×24 grid, newest values on the right.
fn wave(map: &mut Pixmap, kind: Wave, history: &[f32], t: Transform) {
    let color = rgb(0xfbfaf9);
    match kind {
        Wave::Bars => {
            for (i, v) in history.iter().enumerate() {
                let x = 2.75 + i as f32 * 6.0;
                let half = v * 10.0;
                let mut p = PathBuilder::new();
                p.move_to(x, 12.0 - half - 0.01);
                p.line_to(x, 12.0 + half + 0.01);
                stroke(map, &p.finish().expect("bar"), color, 3.5, t);
            }
        }
        Wave::Dots => {
            for (i, v) in history.iter().enumerate() {
                let dot = PathBuilder::from_circle(3.0 + i as f32 * 6.0, 12.0, 1.0 + v * 2.0);
                fill(map, &dot.expect("dot"), color, t);
            }
        }
        Wave::Line => {
            let step = 84.0 / (HISTORY - 1) as f32;
            let y = |i: usize| 12.0 + if i % 2 == 1 { -1.0 } else { 1.0 } * history[i] * 9.0;
            let mut p = PathBuilder::new();
            p.move_to(0.0, y(0));
            for i in 1..history.len() {
                let x = i as f32 * step;
                let mid = x - step / 2.0;
                p.cubic_to(mid, y(i - 1), mid, y(i), x, y(i));
            }
            stroke(map, &p.finish().expect("line"), color, 2.5, t);
        }
    }
}

/// System fonts in order: the first covers Latin and Cyrillic, the rest cover CJK.
#[cfg(windows)]
const FONTS: &[&str] = &["segoeui.ttf", "msyh.ttc", "YuGothR.ttc", "msgothic.ttc"];
#[cfg(target_os = "macos")]
const FONTS: &[&str] = &[
    "/System/Library/Fonts/Helvetica.ttc",
    "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
];

/// Files are memory-mapped, not read: only the pages in use take up memory.
fn font(index: usize) -> Option<&'static FontRef<'static>> {
    static LOADED: [OnceLock<Option<FontRef<'static>>>; FONTS.len()] =
        [const { OnceLock::new() }; FONTS.len()];
    LOADED[index]
        .get_or_init(|| {
            #[cfg(windows)]
            let path = std::path::Path::new(&std::env::var_os("SystemRoot")?)
                .join("Fonts")
                .join(FONTS[index]);
            #[cfg(target_os = "macos")]
            let path = FONTS[index];
            let file = std::fs::File::open(path).ok()?;
            // SAFETY: system fonts are not modified in place while the app runs.
            let data = Box::leak(Box::new(unsafe { memmap2::Mmap::map(&file) }.ok()?));
            FontRef::try_from_slice_and_index(data, 0).ok()
        })
        .as_ref()
}

fn glyph(c: char) -> Option<(usize, GlyphId)> {
    (0..FONTS.len()).find_map(|i| {
        let id = font(i)?.glyph_id(c);
        (id.0 != 0).then_some((i, id))
    })
}

/// A single line cut off on the left: the latest words matter most.
struct Line {
    glyphs: Vec<(usize, GlyphId, f32)>,
    width: f32,
    size: f32,
}

impl Line {
    fn fit(text: &str, size: f32, max: f32) -> Line {
        let full = Line::layout(text.chars(), size);
        if full.width <= max {
            return full;
        }
        let chars: Vec<char> = text.chars().collect();
        // How many trailing characters fit together with the ellipsis.
        let (mut lo, mut hi) = (0, chars.len());
        while lo < hi {
            let mid = (lo + hi).div_ceil(2);
            if Line::tail(&chars, mid, size).width <= max {
                lo = mid;
            } else {
                hi = mid - 1;
            }
        }
        Line::tail(&chars, lo, size)
    }

    fn tail(chars: &[char], n: usize, size: f32) -> Line {
        let tail = chars[chars.len() - n..].iter().copied();
        Line::layout(
            std::iter::once('…').chain(tail.skip_while(|c| *c == ' ')),
            size,
        )
    }

    fn layout(chars: impl Iterator<Item = char>, size: f32) -> Line {
        let mut line = Line {
            glyphs: Vec::new(),
            width: 0.0,
            size,
        };
        for c in chars {
            let Some((f, id)) = glyph(c) else { continue };
            let scaled = scaled(f, size);
            line.glyphs.push((f, id, line.width));
            line.width += scaled.h_advance(id);
        }
        line
    }

    fn draw(&self, map: &mut Pixmap, x: f32, height: f32) {
        // Line height comes from the first font so that CJK glyphs do not make it jump.
        let baseline = font(0).map_or(height * 0.65, |_| {
            let f = scaled(0, self.size);
            (height + f.ascent() + f.descent()) / 2.0
        });
        let (w, h) = (map.width() as i32, map.height() as i32);
        let pixels = map.pixels_mut();
        for &(f, id, dx) in &self.glyphs {
            let font = scaled(f, self.size);
            let glyph = id.with_scale_and_position(font.scale(), ab_glyph::point(x + dx, baseline));
            let Some(outline) = font.font.outline_glyph(glyph) else {
                continue;
            };
            let min = outline.px_bounds().min;
            outline.draw(|gx, gy, cover| {
                let (px, py) = (min.x as i32 + gx as i32, min.y as i32 + gy as i32);
                if (0..w).contains(&px) && (0..h).contains(&py) {
                    let p = &mut pixels[(py * w + px) as usize];
                    let cover = cover.clamp(0.0, 1.0);
                    // The overlay is opaque under the text, so blending the colors is enough.
                    let mix = |bg: u8, fg: f32| (bg as f32 + (fg - bg as f32) * cover) as u8;
                    let (r, g, b) = (
                        mix(p.red(), 251.0),
                        mix(p.green(), 250.0),
                        mix(p.blue(), 249.0),
                    );
                    if let Some(c) = PremultipliedColorU8::from_rgba(r, g, b, 255) {
                        *p = c;
                    }
                }
            });
        }
    }
}

fn scaled(index: usize, size: f32) -> ab_glyph::PxScaleFont<&'static FontRef<'static>> {
    let font = font(index).expect("the font was found earlier");
    // ab_glyph sizes by line height, while font sizes are in em.
    let em = font.units_per_em().unwrap_or(1000.0);
    font.into_scaled(PxScale::from(size * font.height_unscaled() / em))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame(text: &str) -> Frame {
        Frame {
            level: 0.5,
            history: vec![0.5; HISTORY],
            wave: Some(Wave::Bars),
            text: text.into(),
        }
    }

    #[test]
    fn long_text_keeps_its_end_and_the_width_limit() {
        let long = "one two three four five ".repeat(20);
        let line = Line::fit(&long, 15.0, 260.0);
        assert!(line.width <= 260.0 && line.width > 200.0, "{}", line.width);
        assert_eq!(line.glyphs[0].1, glyph('…').unwrap().1);
    }

    #[test]
    fn pill_grows_with_text_and_scale() {
        let empty = draw(&frame(""), 1.0);
        let words = draw(&frame("hello"), 1.0);
        let big = draw(&frame("hello"), 1.5);
        assert_eq!(empty.height(), 48);
        assert!(words.width() > empty.width());
        assert_eq!(big.height(), 72);
        // The corners are transparent, the middle is not.
        assert_eq!(words.pixel(0, 0).unwrap().alpha(), 0);
        assert_eq!(words.pixel(words.width() / 2, 24).unwrap().alpha(), 255);
    }

    #[test]
    fn has_glyphs_for_offered_languages() {
        for c in "aяїğəқöłřñç".chars() {
            assert!(glyph(c).is_some(), "no glyph for {c}");
        }
    }
}
