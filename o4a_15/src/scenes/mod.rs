// The picture: one scene per part of the film (timeline::PARTS), the story
// cards on top, the corner mark, and after the phosphor finish the glance
// reel pasted into its panel, so the apps reach the screen as recorded.
mod card;
pub mod glances;
mod intro;
pub mod question;
mod rain;
mod who;

use demofx::clip::{Clip, ClipSpec};
use demofx::{Cards, PixelSink, Place};

use crate::footage::Footage;
use crate::gfx::{mix, Frame, H, W};
use crate::story;
use crate::timeline::{hash, now, Part, DURATION};

pub const LIME: u32 = 0x50fc00;
pub const EMERALD: u32 = 0x10b981;
pub const MINT: u32 = 0x6ee7b7;
pub const JADE: u32 = 0x2ee6c4;

pub struct Demo {
    cards: Cards,
    footage: Footage,
    glances: glances::Labels,
    rain: rain::Rain,
    o4a: crate::o4a::Mark,
    masks: Vec<(char, demofx::font::Mask)>,
    /// Distance the stars have flown by each 60th of a second.
    travel: Vec<f32>,
}

impl Demo {
    pub fn new(footage: Footage) -> Self {
        Self {
            cards: story::cards(),
            footage,
            glances: glances::Labels::new(),
            rain: rain::Rain::new(),
            o4a: crate::o4a::Mark::load(),
            masks: Vec::new(),
            travel: travel_table(),
        }
    }

    /// Draw the frame at `t`; returns the strength of the phosphor finish.
    pub fn frame(&mut self, f: &mut Frame, t: f32) -> f32 {
        let n = now(t);
        let travel = self.travel(t);
        let logo = match n.part {
            Part::Intro => intro::draw(f, n, t, travel),
            Part::Glances => glances::draw(f, &self.glances, &mut self.masks, n, t, travel),
            Part::Rain => rain::draw(f, &self.rain, n, t),
            Part::Question => question::draw(f, &self.rain, n, t, travel),
            Part::Who => who::draw(f, n, t, travel),
            Part::Card => card::draw(f, &self.o4a, n, t, travel),
        };
        self.cards.draw(f, t, 1.0);
        demofx::logo::corner(f, t, logo);
        1.0
    }

    /// After the finish: the reel in its panel.
    pub fn overlay(&mut self, f: &mut Frame, t: f32) {
        if now(t).part == Part::Glances {
            glances::overlay(f, &mut self.footage, t);
        }
    }

    fn travel(&self, t: f32) -> f32 {
        let i = ((t * 60.0) as usize).min(self.travel.len() - 1);
        self.travel[i]
    }
}

/// How fast the stars fly at `t`, in depths per second. Stars only ever
/// fly forward: the distance is the running sum of this.
pub fn star_speed(t: f32) -> f32 {
    use crate::timeline::{smooth, span};
    let (_, intro_end) = span(Part::Intro);
    let (q0, q1) = span(Part::Question);
    match now(t).part {
        Part::Intro => {
            let build = 0.04 + 0.30 * smooth(t / (intro_end - 2.0));
            let warp = 2.6 * smooth((t - (intro_end - 2.0)) / 2.0).powi(2);
            build + warp
        }
        Part::Glances => 0.10,
        Part::Rain => 0.0,
        Part::Question => 0.9 * smooth((t - (q1 - 2.0)) / 2.0).powi(2) * (t > q0) as u8 as f32,
        Part::Who => 0.45,
        Part::Card => 0.07,
    }
}

fn travel_table() -> Vec<f32> {
    let frames = (DURATION * 60.0) as usize + 2;
    let mut out = Vec::with_capacity(frames);
    let mut d = 0.0;
    for i in 0..frames {
        out.push(d);
        d += star_speed(i as f32 / 60.0) / 60.0;
    }
    out
}

/// Stars flying out of `c`: `travel` the distance flown, `streak` how long
/// each one smears (its speed), `a` the opacity.
pub fn stars(f: &mut Frame, c: (f32, f32), travel: f32, streak: f32, a: f32) {
    if a <= 0.0 {
        return;
    }
    let far = (W as f32).hypot(H as f32) * 0.6;
    for i in 0..700u32 {
        let ang = hash(i) * std::f32::consts::TAU;
        let z = (hash(i + 7919) - travel).rem_euclid(1.0).max(0.02);
        let r = 40.0 / z;
        if r > far {
            continue;
        }
        let near = (1.0 - z).powi(2);
        let len = (streak * 30.0 / z).clamp(1.0, 320.0);
        let rgb = mix(MINT, 0xffffff, hash(i + 31) * 0.8);
        let steps = (len / 3.0).max(1.0) as i32;
        for s in 0..steps {
            let rr = r - s as f32 * 3.0;
            if rr < 0.0 {
                break;
            }
            let (x, y) = (c.0 + ang.cos() * rr, c.1 + ang.sin() * rr);
            let fade = 1.0 - s as f32 / steps as f32;
            f.blend(x as i32, y as i32, rgb, a * (0.25 + 0.75 * near) * fade);
            if near > 0.5 {
                f.blend(x as i32 + 1, y as i32, rgb, a * near * fade * 0.6);
            }
        }
    }
}

/// A synthwave floor: a perspective grid scrolling toward the viewer,
/// `travel` its distance, under a horizon at `horizon`.
pub fn floor(f: &mut Frame, horizon: f32, travel: f32, rgb: u32, a: f32) {
    if a <= 0.0 {
        return;
    }
    let depth = H as f32 - horizon;
    // Rows: lines of constant depth, moving toward the viewer.
    for k in 0..40 {
        let z = 1.0 + k as f32 - (travel * 4.0).fract();
        let y = horizon + depth / z;
        let fade = (1.0 / z).sqrt();
        f.rect(0, y as i32, W as i32, y as i32 + 2, rgb, a * fade);
    }
    // Columns: lines from the vanishing point down and out.
    let cx = W as f32 * 0.5;
    for k in -24..=24 {
        let x_bottom = cx + k as f32 * 160.0;
        for y in (horizon as i32 + 1)..H as i32 {
            let p = (y as f32 - horizon) / depth;
            let x = cx + (x_bottom - cx) * p;
            f.blend(x as i32, y, rgb, a * p.sqrt());
            f.blend(x as i32 + 1, y, rgb, a * p.sqrt() * 0.5);
        }
    }
    // The horizon glows.
    for d in 0..60 {
        let k = 1.0 - d as f32 / 60.0;
        f.rect(
            0,
            horizon as i32 - d,
            W as i32,
            horizon as i32 - d + 1,
            rgb,
            a * 0.25 * k * k,
        );
    }
}

/// Raster bars: horizontal bands of light swinging on sines, the oldest
/// trick of the scene. `beat` 0..1 brightens them on the kick.
pub fn raster_bars(f: &mut Frame, t: f32, colours: &[u32], beat: f32, a: f32) {
    if a <= 0.0 {
        return;
    }
    for (i, rgb) in colours.iter().enumerate() {
        let phase = t * 1.3 + i as f32 * 0.55;
        let cy = H as f32 * 0.5 + phase.sin() * H as f32 * 0.36;
        for d in -34i32..=34 {
            let k = 1.0 - (d as f32 / 34.0).abs();
            let shade = mix(0x000000, *rgb, k.powf(0.7));
            let hi = mix(shade, 0xffffff, (k - 0.85).max(0.0) * 4.0);
            let y = cy as i32 + d;
            f.rect(
                0,
                y,
                W as i32,
                y + 1,
                hi,
                a * (0.75 + 0.25 * beat) * k.sqrt(),
            );
        }
    }
}

/// A faint dot every 40 pixels: the graph paper the scenes sit on.
pub fn dot_grid(f: &mut Frame, rgb: u32, a: f32) {
    if a <= 0.0 {
        return;
    }
    for y in (20..H as i32).step_by(40) {
        for x in (20..W as i32).step_by(40) {
            f.blend(x, y, rgb, a);
            f.blend(x + 1, y, rgb, a * 0.5);
        }
    }
}

/// A glyphfx clip drawn through a pixel sink at `place`, `idx` frames in.
pub fn draw_clip(
    f: &mut Frame,
    masks: &mut Vec<(char, demofx::font::Mask)>,
    clip: &Clip,
    place: Place,
    idx: usize,
    gain: f32,
) {
    let mut sink = PixelSink::new(f, place, masks);
    clip.draw(&mut sink, idx, 0, 0, gain);
}

pub fn clip(effect: &str, text: &str, cols: usize, seed: u64, opts: &[&str]) -> Clip {
    let c = Clip::render(&ClipSpec {
        effect,
        text,
        cols,
        rows: 1,
        seed,
        opts,
    });
    assert!(!c.is_empty(), "glyphfx left {text} empty");
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stars_only_fly_forward() {
        let table = travel_table();
        for w in table.windows(2) {
            assert!(w[1] >= w[0]);
        }
    }
}
