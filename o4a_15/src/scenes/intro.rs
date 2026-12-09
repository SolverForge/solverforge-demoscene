// Intro: out of the dark, stars begin to move. The SolverForge mark draws
// itself in the middle of the frame, the name beams in under it, and on the
// last bar the stars stretch into a warp and the camera flies through the
// mark into the first app.
use demofx::logo::{draw as draw_logo, LogoState};

use super::{dot_grid, stars, EMERALD, LIME};
use crate::gfx::Frame;
use crate::scenes::star_speed;
use crate::timeline::{smooth, Now, BAR, BEAT};

const MARK: (f32, f32) = (960.0, 430.0);

/// Returns the corner mark's gain: none here, the mark is the scene.
pub fn draw(f: &mut Frame, n: Now, t: f32, travel: f32) -> f32 {
    let warp = smooth((n.local - (n.len - BAR)) / BAR);
    f.gradient(&[0x000000, 0x010604, 0x020a07, 0x000000]);
    dot_grid(
        f,
        EMERALD,
        0.10 * smooth((n.local - 1.0) / 2.0) * (1.0 - warp),
    );

    // A slow glow behind the mark, breathing on the beat once the pulse
    // has started (bar 2).
    let pulse = if n.local > 2.0 * BAR {
        (-(n.local % BEAT) * 5.0).exp()
    } else {
        0.0
    };
    let rise = smooth(n.local / 4.0);
    f.glow(
        MARK.0,
        MARK.1,
        520.0,
        EMERALD,
        (0.10 + 0.06 * pulse) * rise * (1.0 - warp),
    );

    stars(
        f,
        (MARK.0, MARK.1),
        travel,
        star_speed(t),
        smooth(n.local / 1.5),
    );

    // The mark: draws itself over bars 1 and 2, then holds; on the warp
    // it grows past the edges of the frame as we fly through it.
    let progress = smooth((n.local - 1.2) / 3.8);
    let radius = 200.0 * (1.0 + 9.0 * warp.powi(3));
    let gain = smooth((n.local - 1.0) / 0.6) * (1.0 - smooth((warp - 0.55) / 0.4));
    if gain > 0.0 {
        draw_logo(f, &LogoState::sized(MARK.0, MARK.1, radius, progress, gain));
    }

    // A flash on the downbeat of the drop.
    let flash = smooth((n.local - (n.len - 0.25)) / 0.25);
    if flash > 0.0 {
        f.rect(0, 0, 1920, 1080, LIME, 0.35 * flash);
        f.rect(0, 0, 1920, 1080, 0xffffff, 0.45 * flash);
    }
    0.0
}
