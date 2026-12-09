// The end card: what, when, where. The event heads it, the community's
// name with the Optimization4All mark beside it; under it the SolverForge
// mark draws itself, and the lines land one by one, each on its beat: the
// talk's title, the speaker, the day, the hour in three zones, how to come.
// A slow floor and drifting stars keep the frame alive while it is read,
// and the mark swells with the score's final cadence.
use demofx::logo::{draw as draw_logo, LogoState};

use super::{floor, stars, EMERALD, JADE};
use crate::gfx::Frame;
use crate::o4a::Mark;
use crate::scenes::star_speed;
use crate::story::{COMMUNITY, COMMUNITY_AT};
use crate::timeline::{smooth, Now, BAR, BEAT};

const MARK: (f32, f32) = (960.0, 194.0);
const HORIZON: f32 = 900.0;

/// Returns the corner mark's gain: none, the large mark is up.
pub fn draw(f: &mut Frame, o4a: &Mark, n: Now, t: f32, travel: f32) -> f32 {
    let beat = (-(t % BEAT) * 5.0).exp();
    // The cadence: the last two bars, the tonic held.
    let cadence = smooth((n.local - (n.len - 2.0 * BAR)) / 0.5);
    f.gradient(&[0x000000, 0x010805, 0x03120c, 0x000000]);
    stars(f, (960.0, 520.0), travel, star_speed(t), 0.55);
    floor(f, HORIZON, travel, EMERALD, 0.35);
    f.glow(
        MARK.0,
        MARK.1,
        260.0,
        JADE,
        0.08 + 0.05 * beat * (1.0 - cadence) + 0.12 * cadence,
    );
    let progress = smooth(n.local / 1.6);
    draw_logo(f, &LogoState::sized(MARK.0, MARK.1, 70.0, progress, 1.0));
    // The Optimization4All mark, a gap's width left of the name, centred
    // on its line; it fades in as the name starts to decrypt.
    let name_w = "OPTIMIZATION4ALL COMMUNITY CONNECT".len() as i32 * COMMUNITY.cell_w as i32;
    let centre = COMMUNITY.x + (COMMUNITY.cols() * COMMUNITY.cell_w) as i32 / 2;
    let x = centre - name_w / 2 - 18 - o4a.w as i32;
    let y = COMMUNITY.y + COMMUNITY.cell_h as i32 / 2 - o4a.h as i32 / 2;
    o4a.draw(f, x, y, smooth((t - COMMUNITY_AT) / 0.5));
    0.0
}
