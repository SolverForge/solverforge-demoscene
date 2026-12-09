// Rain: the claim. The glance panel has closed into a line; generated code
// pours out of it and from the top of the frame, faster and denser every
// beat, until the screen is nearly all code. The words float on top of it:
// coding agents can now write a working optimizer in a few prompts.
use super::{EMERALD, LIME};
use crate::gfx::{mix, Frame, H, W};
use crate::timeline::{hash, smooth, span, Now, Part, BEAT};

const CW: i32 = 20;
const CH: i32 = 18;
const COLS: i32 = W as i32 / CW;
const DROPS: u32 = 12;
/// Where the panel closed: the first drops fall out of this line.
const SEAM: f32 = 530.0;

const CODE: &str = "fn main() { let mut best = plan.clone(); for step in 0..steps { \
let m = moves.pick(&mut rng); let delta = score.delta(&plan, &m); if delta >= 0 \
{ plan.apply(m); } if plan.better(&best) { best = plan.clone(); } } } \
impl Rule for Coverage { fn penalty(&self, s: &Shift) -> i64 { 1 } } \
struct Assignment { who: usize, slot: usize } let rules = vec![overlap, rest, skill]; \
match next { Some(x) => keep(x), None => break } while let Some(v) = queue.pop() { \
visit(v); } #[derive(Clone)] pub struct Plan { slots: Vec<Option<usize>> } ";

pub struct Rain {
    code: Vec<char>,
}

impl Rain {
    pub fn new() -> Self {
        Self {
            code: CODE.chars().filter(|c| !c.is_whitespace()).collect(),
        }
    }

    /// The rain as it stands at `at`, drawn with opacity `a`; `grey` 0..1
    /// drains its colour (the freeze in the question).
    pub fn draw_at(&self, f: &mut Frame, at: f32, a: f32, grey: f32) {
        if a <= 0.0 {
            return;
        }
        let (start, end) = span(Part::Rain);
        let len = end - start;
        let tick = (at * 14.0) as u32;
        for col in 0..COLS {
            for k in 0..DROPS {
                let id = col as u32 * 131 + k * 7919;
                // Later drops come thicker: each launches at its moment,
                // and only if the rain is already dense enough by then.
                let launch = (k as f32 + hash(id)) / DROPS as f32 * len * 0.92;
                let density = 0.12 + 0.88 * smooth(launch / (len * 0.8));
                if hash(id + 1) > density {
                    continue;
                }
                let age = at - start - launch;
                if age < 0.0 {
                    continue;
                }
                let urgency = 1.0 + 2.2 * smooth(launch / len);
                let speed = (420.0 + 520.0 * hash(id + 2)) * urgency;
                let cells = 10 + (hash(id + 3) * (12.0 + 34.0 * launch / len)) as i32;
                let from_seam = k < 2;
                let y0 = if from_seam {
                    SEAM
                } else {
                    -(cells * CH) as f32
                };
                let head = y0 + age * speed;
                let x = col * CW;
                for r in 0..cells {
                    let y = head as i32 - r * CH;
                    if y < -CH || y >= H as i32 {
                        continue;
                    }
                    if from_seam && (y as f32) < SEAM {
                        continue;
                    }
                    let flick = hash(id + r as u32 * 31 + tick * (r < 3) as u32);
                    let ch = self.code[((id + r as u32 * 17) as usize + (flick * 9.0) as usize)
                        % self.code.len()];
                    let fall = 1.0 - r as f32 / cells as f32;
                    let rgb = if r == 0 {
                        0xf0fff4
                    } else {
                        mix(EMERALD, LIME, fall)
                    };
                    let rgb = mix(rgb, 0x5a6b63, grey);
                    f.char_at(x, y, ch, 2, rgb, a * (0.25 + 0.75 * fall));
                }
            }
        }
    }
}

pub fn draw(f: &mut Frame, rain: &Rain, n: Now, t: f32) -> f32 {
    let beat = (-(t % BEAT) * 7.0).exp();
    f.gradient(&[0x000000, 0x010603, 0x000000]);
    // The seam the panel closed into, fading as the code takes over.
    let seam = 1.0 - smooth(n.local / 1.2);
    f.rect(0, SEAM as i32 - 1, W as i32, SEAM as i32 + 1, LIME, seam);
    f.glow(960.0, SEAM, 900.0, EMERALD, 0.2 * seam);
    rain.draw_at(f, t, 1.0, 0.0);
    // The pressure builds: the frame pulses harder on each beat.
    let build = smooth(n.local / n.len);
    f.glow(960.0, 540.0, 1200.0, EMERALD, 0.10 * beat * build);
    1.0
}
