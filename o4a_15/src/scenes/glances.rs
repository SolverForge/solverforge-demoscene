// Glances: "any planning problem", shown rather than argued. Five real
// SolverForge apps, recorded by seshat as they solve (the production's
// build_cut.sh), one per cut on the beat: a hospital roster, a fleet's
// maintenance plan, warehouse picking, school timetables and field-service
// routes around Bergamo. Each glance runs from the unsolved plan to the
// solved one. The reel sits in a lit panel over raster light; a slice
// glitch marks each cut, and the domain's name decrypts under it.
use demofx::clip::Clip;
use demofx::Place;

use super::{clip, draw_clip, raster_bars, stars, EMERALD, JADE, LIME, MINT};
use crate::footage::Footage;
use crate::gfx::Frame;
use crate::scenes::star_speed;
use crate::timeline::{hash, smooth, span, Now, Part, BEAT};

/// x, y, w, h of the reel in the frame (16:9, the cut's own size).
pub const PANEL: (i32, i32, i32, i32) = (288, 152, 1344, 756);
/// Film time of the reel's first frame.
pub const REEL_FROM: f32 = span(Part::Glances).0;

/// (from, to, label), film seconds: the cut table of build_cut.sh.
pub const GLANCES: [(f32, f32, &str); 5] = [
    (10.0, 12.5, "NURSE ROSTERS"),
    (12.5, 15.0, "FLEET MAINTENANCE"),
    (15.0, 17.5, "WAREHOUSE PICKING"),
    (17.5, 20.0, "SCHOOL TIMETABLES"),
    (20.0, 22.0, "FIELD SERVICE ROUTES"),
];

const LABEL: Place = Place::new(0, 934, 1920, 28, 50);
const OPEN: f32 = 0.35;
const GLITCH: f32 = 0.16;

pub struct Labels(Vec<Clip>);

impl Labels {
    pub fn new() -> Self {
        Self(
            GLANCES
                .iter()
                .enumerate()
                .map(|(i, (_, _, label))| {
                    let text = format!("{:02}  {label}", i + 1);
                    clip(
                        "decrypt",
                        &text,
                        LABEL.cols(),
                        40 + i as u64,
                        &["--final-gradient-stops", "50fc00", "e8ffd6"],
                    )
                })
                .collect(),
        )
    }
}

fn glance_at(t: f32) -> Option<(usize, f32)> {
    GLANCES
        .iter()
        .position(|(a, b, _)| (*a..*b).contains(&t))
        .map(|i| (i, t - GLANCES[i].0))
}

/// How open the panel is, 0..1: it opens out of a line on the drop and
/// closes into one at the end of the part.
fn openness(n: Now) -> f32 {
    smooth(n.local / OPEN) * (1.0 - smooth((n.local - (n.len - OPEN)) / OPEN))
}

pub fn draw(
    f: &mut Frame,
    labels: &Labels,
    masks: &mut Vec<(char, demofx::font::Mask)>,
    n: Now,
    t: f32,
    travel: f32,
) -> f32 {
    let beat = (-(t % BEAT) * 6.0).exp();
    f.gradient(&[0x000000, 0x020b07, 0x03130d, 0x000000]);
    stars(f, (960.0, 530.0), travel, star_speed(t), 0.6);
    raster_bars(f, t, &[0x0b5e44, 0x0a3d5c, 0x2a6b08], beat, 0.45);

    // The panel: a black well (the reel lands in it after the finish), a
    // lit edge and corner brackets that kick on the beat.
    let (x, y, w, h) = PANEL;
    let open = openness(n);
    let cy = y + h / 2;
    let half = (h as f32 * 0.5 * open) as i32;
    let (top, bottom) = (cy - half.max(1), cy + half.max(1));
    f.rect(x - 22, top - 22, x + w + 22, bottom + 22, 0x000000, 0.55);
    f.rect(x, top, x + w, bottom, 0x000000, 1.0);
    let edge = crate::gfx::mix(EMERALD, LIME, beat * 0.6);
    for d in 1..=3 {
        let a = 1.0 - (d - 1) as f32 * 0.3;
        f.rect(x - d, top - d, x + w + d, top - d + 1, edge, a);
        f.rect(x - d, bottom + d - 1, x + w + d, bottom + d, edge, a);
        f.rect(x - d, top - d, x - d + 1, bottom + d, edge, a);
        f.rect(x + w + d - 1, top - d, x + w + d, bottom + d, edge, a);
    }
    let arm = 46 + (beat * 10.0) as i32;
    for (bx, by, sx, sy) in [
        (x - 14, top - 14, 1, 1),
        (x + w + 14, top - 14, -1, 1),
        (x - 14, bottom + 14, 1, -1),
        (x + w + 14, bottom + 14, -1, -1),
    ] {
        let (x0, x1) = (bx.min(bx + sx * arm), bx.max(bx + sx * arm));
        let (y0, y1) = (by.min(by + sy * arm), by.max(by + sy * arm));
        f.rect(x0, by - 2, x1, by + 2, MINT, open);
        f.rect(bx - 2, y0, bx + 2, y1, MINT, open);
    }

    // The cut: a lime flash along the edge.
    if let Some((i, local)) = glance_at(t) {
        if i > 0 && local < GLITCH {
            let k = 1.0 - local / GLITCH;
            f.glow(
                x as f32 + w as f32 * hash(i as u32),
                cy as f32,
                700.0,
                LIME,
                0.25 * k,
            );
        }
        // The label, decrypting in over 0.6 s, out with the panel.
        let c = &labels.0[i];
        let idx = (local * 60.0 * (c.seconds() / 0.6).max(1.0)) as usize;
        draw_clip(f, masks, c, LABEL, idx, open);
    }
    f.glow(960.0, cy as f32, 900.0, JADE, 0.05 * open);
    1.0
}

/// The reel's frame, pasted over the finished picture.
pub fn overlay(f: &mut Frame, footage: &mut Footage, t: f32) {
    let n = crate::timeline::now(t);
    let open = openness(n);
    let h = PANEL.3;
    let half = (h as f32 * 0.5 * open) as i32;
    if half <= 0 {
        return;
    }
    let rows = (h / 2 - half, h / 2 + half);
    let glitch = glance_at(t)
        .filter(|(i, local)| *i > 0 && *local < GLITCH)
        .map(|(i, local)| (i, 1.0 - local / GLITCH));
    footage.draw(f, t, rows, |row| match glitch {
        Some((i, k)) => {
            let band = (row / 18) as u32 + i as u32 * 97;
            let r = hash(band);
            if r > 0.55 {
                ((hash(band + 7) - 0.5) * 260.0 * k) as i32
            } else {
                0
            }
        }
        None => 0,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glances_fill_the_part_on_the_beat() {
        let (a, b) = span(Part::Glances);
        assert_eq!(GLANCES[0].0, a);
        assert_eq!(GLANCES[GLANCES.len() - 1].1, b);
        for w in GLANCES.windows(2) {
            assert_eq!(w[0].1, w[1].0);
        }
        for (from, _, _) in GLANCES {
            assert!(((from - a) / BEAT).fract().abs() < 1e-4, "cut off the beat");
        }
    }

    #[test]
    fn the_labels_fit_their_line() {
        for (_, _, label) in GLANCES {
            assert!(label.len() + 6 <= LABEL.cols());
        }
    }
}
