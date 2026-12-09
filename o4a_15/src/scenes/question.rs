// Question: the music stops dead and the code freezes where it was, its
// colour drained. Over the still, grey wall the question is asked, with a
// slow heartbeat of light behind it. On the last bar the frozen code falls
// away and stars begin to move again, out of the dark, into who is asking.
use super::rain::Rain;
use super::{stars, EMERALD, JADE};
use crate::gfx::Frame;
use crate::scenes::star_speed;
use crate::timeline::{smooth, span, Now, Part, BAR};

/// The heartbeat: two soft beats at the top of each bar (the score's
/// sub pulse on the same bars).
pub const HEART: [f32; 2] = [0.0, 0.32];

pub fn draw(f: &mut Frame, rain: &Rain, n: Now, t: f32, travel: f32) -> f32 {
    f.clear(0x000000);
    let (_, rain_to) = span(Part::Rain);
    let drain = smooth(n.local / 0.9);
    let away = smooth((n.local - (n.len - BAR)) / (BAR * 0.8));
    let still = 1.0 - 0.82 * smooth((n.local - 0.3) / 1.6);
    rain.draw_at(f, rain_to - 1.0 / 60.0, still * (1.0 - away), drain);

    let bar = n.local % BAR;
    let heart: f32 = HEART
        .iter()
        .map(|h| {
            let age = bar - h;
            if age >= 0.0 {
                (-age * 6.0).exp()
            } else {
                0.0
            }
        })
        .sum();
    let lit = smooth((n.local - 0.4) / 1.0);
    f.glow(960.0, 520.0, 760.0, EMERALD, 0.10 * heart * lit);
    f.glow(960.0, 520.0, 380.0, JADE, 0.05 * lit);

    stars(f, (960.0, 540.0), travel, star_speed(t), away);
    0.6
}
