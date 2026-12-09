// Who: the music comes back on the downbeat with a flash. Raster bars
// swing over a synthwave floor racing toward us while the stars fly; the
// name beams in, and under it the one line about him.
use super::{floor, raster_bars, stars, EMERALD, LIME};
use crate::gfx::Frame;
use crate::scenes::star_speed;
use crate::timeline::{smooth, Now, BEAT};

const HORIZON: f32 = 760.0;

pub fn draw(f: &mut Frame, n: Now, t: f32, travel: f32) -> f32 {
    let beat = (-(t % BEAT) * 6.0).exp();
    let come = smooth(n.local / 0.6);
    f.gradient(&[0x000000, 0x02100a, 0x041a10, 0x000000]);
    stars(
        f,
        (960.0, HORIZON - 120.0),
        travel,
        star_speed(t),
        0.8 * come,
    );
    raster_bars(
        f,
        t,
        &[0x0f7a55, 0x1f8f0a, 0x0b6f8c, 0x12a374],
        beat,
        0.55 * come,
    );
    floor(f, HORIZON, travel, EMERALD, 0.55 * come);
    f.rect(0, HORIZON as i32, 1920, 1080, 0x000000, 0.25);
    floor(f, HORIZON, travel, LIME, 0.25 * come * beat);

    let flash = 1.0 - smooth(n.local / 0.25);
    if flash > 0.0 {
        f.rect(0, 0, 1920, 1080, LIME, 0.3 * flash);
        f.rect(0, 0, 1920, 1080, 0xffffff, 0.4 * flash);
    }
    1.0
}
