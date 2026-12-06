//! The tray icon. Set MS_ICON_SHEET=<file.png> to write every state side by side and look.

use ms_core::icon::render;
use ms_core::tray::Face;
use tiny_skia::{Color, IntSize, Pixmap, PixmapPaint, Transform};

const FACES: [Face; 10] = [
    Face::Minutes(45), Face::Minutes(23), Face::Minutes(58), Face::Minutes(67), Face::Hours(1),
    Face::Soon(12), Face::Soon(9), Face::Adhan, Face::Mark, Face::Paused,
];

#[test]
fn every_state_draws_at_every_size_and_differs() {
    for size in [16, 20, 24, 32, 48] {
        let drawn: Vec<Vec<u8>> = FACES.iter().chain([&Face::Alert]).map(|f| render(*f, 0.4, false, size)).collect();
        for (i, a) in drawn.iter().enumerate() {
            assert_eq!(a.len(), (size * size * 4) as usize);
            assert!(a.chunks(4).any(|p| p[3] == 255), "something solid");
            assert!(drawn[i + 1..].iter().all(|b| a != b));
        }
    }
}

#[test]
fn the_taskbars_theme_changes_the_ink() {
    assert_ne!(render(Face::Mark, 0.0, true, 16), render(Face::Mark, 0.0, false, 16));
}

#[test]
fn sheet() {
    let Ok(out) = std::env::var("MS_ICON_SHEET") else { return };
    let digits: Vec<Face> = FACES.into_iter().chain([Face::Alert, Face::Minutes(10), Face::Minutes(36)]).collect();
    let cell = 76;
    let mut sheet = Pixmap::new(cell * digits.len() as u32, 4 * cell).unwrap();
    sheet.fill(Color::from_rgba8(32, 32, 32, 255));
    for (row, (light, size)) in [(false, 64), (false, 16), (true, 64), (true, 16)].into_iter().enumerate() {
        if light {
            let r = tiny_skia::Rect::from_xywh(0.0, (row as u32 * cell) as f32, sheet.width() as f32, cell as f32).unwrap();
            let mut p = tiny_skia::Paint::default();
            p.set_color(Color::from_rgba8(238, 241, 246, 255));
            sheet.fill_rect(r, &p, Transform::identity(), None);
        }
        for (i, face) in digits.iter().enumerate() {
            let mut rgba = render(*face, 0.4, light, size);
            for p in rgba.chunks_mut(4) {
                let a = u16::from(p[3]);
                for k in 0..3 {
                    p[k] = ((u16::from(p[k]) * a + 127) / 255) as u8;
                }
            }
            let icon = Pixmap::from_vec(rgba, IntSize::from_wh(size, size).unwrap()).unwrap();
            sheet.draw_pixmap((i as u32 * cell + 6) as i32, (row as u32 * cell + 6) as i32, icon.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
        }
    }
    sheet.save_png(out).unwrap();
}
