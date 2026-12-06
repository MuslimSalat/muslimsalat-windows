//! Draws the notification-area icon. A tray icon cannot hold text, so digits are drawn here, on
//! the design's 16-pixel grid, for whatever size Windows asks.

use crate::tray::Face;
use tiny_skia::{Color, FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Rect, Stroke, Transform};

const GOLD: (u8, u8, u8) = (0xE8, 0xB8, 0x3A);
const GOLD_ON_LIGHT: (u8, u8, u8) = (0x9A, 0x6F, 0x00);
const ON_GOLD: (u8, u8, u8) = (0x1A, 0x14, 0x00);

struct Canvas {
    pixmap: Pixmap,
    scale: f32,
}

fn paint(c: (u8, u8, u8), alpha: u8) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color(Color::from_rgba8(c.0, c.1, c.2, alpha));
    p.anti_alias = true;
    p
}

impl Canvas {
    fn fill(&mut self, path: Option<Path>, color: (u8, u8, u8), alpha: u8) {
        if let Some(p) = path {
            self.pixmap.fill_path(&p, &paint(color, alpha), FillRule::Winding, Transform::from_scale(self.scale, self.scale), None);
        }
    }

    fn stroke(&mut self, path: Option<Path>, color: (u8, u8, u8), width: f32) {
        if let Some(p) = path {
            let s = Stroke { width, line_cap: LineCap::Round, line_join: LineJoin::Round, ..Stroke::default() };
            self.pixmap.stroke_path(&p, &paint(color, 255), &s, Transform::from_scale(self.scale, self.scale), None);
        }
    }
}

fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    let r = r.min(w / 2.0).min(h / 2.0);
    if r <= 0.0 {
        return Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect);
    }
    let k = r * 0.4477;
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - k, y, x + w, y + k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + k, y + h, x, y + h - k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + k, x + k, y, x + r, y);
    p.close();
    p.finish()
}

/// One character in a box 4 wide and 6.8 high, as lines to be stroked.
fn glyph(c: char, x: f32, y: f32) -> Option<Path> {
    let mut p = PathBuilder::new();
    macro_rules! m { ($a:expr, $b:expr) => { p.move_to(x + $a, y + $b) } }
    macro_rules! l { ($a:expr, $b:expr) => { p.line_to(x + $a, y + $b) } }
    macro_rules! c { ($a:expr, $b:expr, $c:expr, $d:expr, $e:expr, $f:expr) => { p.cubic_to(x + $a, y + $b, x + $c, y + $d, x + $e, y + $f) } }
    match c {
        '0' => {
            m!(2.0, 0.0);
            c!(4.7, 0.0, 4.7, 6.8, 2.0, 6.8);
            c!(-0.7, 6.8, -0.7, 0.0, 2.0, 0.0);
        }
        '1' => {
            m!(0.5, 1.5);
            l!(2.6, 0.0);
            l!(2.6, 6.8);
        }
        '2' => {
            m!(0.1, 1.7);
            c!(0.3, -0.6, 3.9, -0.6, 3.9, 1.8);
            c!(3.9, 3.3, 2.4, 4.3, 0.1, 6.8);
            l!(4.0, 6.8);
        }
        '3' => {
            m!(0.2, 0.8);
            c!(1.3, -0.5, 3.8, -0.2, 3.8, 1.6);
            c!(3.8, 2.8, 2.8, 3.3, 1.5, 3.3);
            c!(2.9, 3.3, 4.0, 3.9, 4.0, 5.1);
            c!(4.0, 7.1, 1.1, 7.4, 0.0, 6.0);
        }
        '4' => {
            m!(3.0, 6.8);
            l!(3.0, 0.0);
            l!(0.0, 4.8);
            l!(4.0, 4.8);
        }
        '5' => {
            m!(3.7, 0.0);
            l!(0.5, 0.0);
            l!(0.2, 3.2);
            c!(1.4, 2.1, 4.0, 2.3, 4.0, 4.6);
            c!(4.0, 7.1, 1.1, 7.4, 0.0, 6.1);
        }
        '6' => {
            m!(3.5, 0.3);
            c!(1.2, -0.4, 0.0, 1.7, 0.0, 4.5);
            c!(0.0, 7.6, 4.0, 7.6, 4.0, 4.6);
            c!(4.0, 2.2, 1.0, 1.9, 0.1, 3.8);
        }
        '7' => {
            m!(0.0, 0.0);
            l!(4.0, 0.0);
            l!(1.4, 6.8);
        }
        '8' => {
            m!(2.0, 0.0);
            c!(4.3, 0.0, 4.3, 3.2, 2.0, 3.2);
            c!(-0.3, 3.2, -0.3, 0.0, 2.0, 0.0);
            m!(2.0, 3.2);
            c!(4.7, 3.2, 4.7, 6.8, 2.0, 6.8);
            c!(-0.7, 6.8, -0.7, 3.2, 2.0, 3.2);
        }
        '9' => {
            m!(0.5, 6.5);
            c!(2.8, 7.2, 4.0, 5.1, 4.0, 2.3);
            c!(4.0, -0.8, 0.0, -0.8, 0.0, 2.2);
            c!(0.0, 4.6, 3.0, 4.9, 3.9, 3.0);
        }
        'h' => {
            m!(0.4, 0.0);
            l!(0.4, 6.8);
            m!(0.4, 4.2);
            c!(1.0, 2.1, 3.7, 2.1, 3.7, 4.4);
            l!(3.7, 6.8);
        }
        _ => return None,
    }
    p.finish()
}

/// Up to two characters, centred.
fn number(c: &mut Canvas, text: &str, y: f32, color: (u8, u8, u8)) {
    const WIDTH: f32 = 4.0;
    const GAP: f32 = 2.9;
    let chars: Vec<char> = text.chars().take(2).collect();
    let total = WIDTH * chars.len() as f32 + GAP * chars.len().saturating_sub(1) as f32;
    let mut x = 8.0 - total / 2.0;
    for ch in chars {
        c.stroke(glyph(ch, x, y), color, 1.9);
        x += WIDTH + GAP;
    }
}

/// The sun's path over a dome.
fn mark(c: &mut Canvas, ink: (u8, u8, u8), sun: (u8, u8, u8)) {
    let mut arc = PathBuilder::new();
    arc.move_to(1.6, 9.0);
    arc.cubic_to(1.6, 5.465, 4.465, 2.6, 8.0, 2.6);
    arc.cubic_to(11.535, 2.6, 14.4, 5.465, 14.4, 9.0);
    c.stroke(arc.finish(), ink, 1.2);
    c.fill(PathBuilder::from_circle(12.5, 4.5, 2.4), sun, 255);
    let mut dome = PathBuilder::new();
    dome.move_to(4.4, 13.2);
    dome.cubic_to(3.4, 11.4, 4.4, 10.3, 6.3, 9.5);
    dome.cubic_to(7.3, 9.1, 7.9, 8.5, 8.0, 7.4);
    dome.cubic_to(8.1, 8.5, 8.7, 9.1, 9.7, 9.5);
    dome.cubic_to(11.6, 10.3, 12.6, 11.4, 11.6, 13.2);
    dome.close();
    c.fill(dome.finish(), ink, 255);
    c.fill(rounded(3.6, 13.9, 8.8, 1.5, 0.75), ink, 255);
}

/// RGBA pixels, `size` square, not premultiplied. `progress` is how far the current prayer's time
/// has run, 0 to 1.
pub fn render(face: Face, progress: f32, light_taskbar: bool, size: u32) -> Vec<u8> {
    let size = size.clamp(16, 256);
    let Some(pixmap) = Pixmap::new(size, size) else { return Vec::new() };
    let mut c = Canvas { pixmap, scale: size as f32 / 16.0 };
    let ink = if light_taskbar { (0x11, 0x11, 0x11) } else { (0xFF, 0xFF, 0xFF) };
    let sun = if light_taskbar { GOLD_ON_LIGHT } else { GOLD };
    match face {
        Face::Minutes(n) | Face::Hours(n) => {
            let text = if matches!(face, Face::Hours(_)) { format!("{}h", n.min(9)) } else { n.min(99).to_string() };
            number(&mut c, &text, 3.6, ink);
            c.fill(rounded(1.0, 13.8, 14.0, 1.8, 0.9), ink, 72);
            let done = 14.0 * progress.clamp(0.0, 1.0);
            if done >= 0.5 {
                c.fill(rounded(1.0, 13.8, done, 1.8, 0.9), sun, 255);
            }
        }
        Face::Soon(n) => {
            c.fill(rounded(0.0, 0.0, 16.0, 16.0, 3.5), GOLD, 255);
            number(&mut c, &n.min(99).to_string(), 4.6, ON_GOLD);
        }
        Face::Adhan => {
            c.fill(rounded(0.0, 0.0, 16.0, 16.0, 3.5), GOLD, 255);
            c.fill(rounded(4.8, 4.8, 6.4, 6.4, 1.0), ON_GOLD, 255);
        }
        Face::Mark => mark(&mut c, ink, sun),
        Face::Paused => {
            mark(&mut c, ink, sun);
            let mut line = PathBuilder::new();
            line.move_to(2.0, 2.0);
            line.line_to(14.0, 14.0);
            c.stroke(line.finish(), ink, 1.6);
        }
        Face::Alert => {
            mark(&mut c, ink, sun);
            c.fill(PathBuilder::from_circle(12.2, 11.8, 3.9), (0xE0, 0x66, 0x2E), 255);
            c.fill(rounded(11.55, 9.4, 1.3, 3.0, 0.3), (0xFF, 0xFF, 0xFF), 255);
            c.fill(rounded(11.55, 13.0, 1.3, 1.3, 0.3), (0xFF, 0xFF, 0xFF), 255);
        }
    }
    c.pixmap.pixels().iter().flat_map(|p| {
        let u = p.demultiply();
        [u.red(), u.green(), u.blue(), u.alpha()]
    }).collect()
}
