// O4A_15 soundtrack, written for this film.
//
// A minor at 120 BPM, harmonic where the dominant comes (E major, its G#),
// one bar every two seconds, every part on the film's bar lines
// (timeline::PARTS):
//   intro     a pad out of the dark, then a pulse arp; a kick and the bass
//             from bar 2; a snare roll and a riser into the drop;
//   glances   the drop, one app per beat cut: four on the floor, gated
//             snare, octave bass, supersaw stabs in a 3-3-2, and the lead's
//             motif, a question that climbs to a bent fifth and steps back,
//             once over Am - F - Dm - E and again an octave up;
//   rain      Dm - E - E: the hats open, the snare doubles and rolls, the
//             lead holds and tremolos higher while a riser climbs, and on
//             the bar line everything stops dead, reverb tails and all;
//   question  silence but for a low A drone, a heartbeat under each bar and
//             a bell asking three falling notes; a reversed swell into
//   who       the drop again, F - G - Am - E, the motif developed high with
//             a wide bend and a dive at its end;
//   card      Am - F - Dm - E - F - G under the end card, the lead's calm
//             answer in long notes, and the cadence: Am held, drums out, the
//             last A of the lead ringing to the end.
//
// The sound is the series' synthwave: detuned saws, a square-ish lead that
// glides and bends, a gated snare, ping-pong echo and a sidechain pump.
// Rendered once, sample by sample; live playback and the WAV read the same
// buffer.
use crate::timeline::{bars, part_of_bar, Part, BAR, BEAT, DURATION, STEP, TOTAL_BARS};

pub const SAMPLE_RATE: u32 = 44_100;
const TAU: f32 = std::f32::consts::TAU;

fn hz(midi: f32) -> f32 {
    440.0 * 2f32.powf((midi - 69.0) / 12.0)
}

// ── Harmony ──────────────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Chord {
    Am,
    F,
    Dm,
    E,
    G,
}
use Chord::*;

impl Chord {
    fn root(self) -> f32 {
        match self {
            Am => 45.0,
            F => 41.0,
            Dm => 38.0,
            E => 40.0,
            G => 43.0,
        }
    }
    /// Pad voicing, voice-led around C4.
    fn voicing(self) -> [f32; 4] {
        match self {
            Am => [57.0, 60.0, 64.0, 69.0],
            F => [53.0, 57.0, 60.0, 65.0],
            Dm => [57.0, 62.0, 65.0, 69.0],
            E => [56.0, 59.0, 64.0, 68.0],
            G => [55.0, 59.0, 62.0, 67.0],
        }
    }
    /// Pitch classes of the triad.
    #[cfg(test)]
    fn tones(self) -> [i32; 3] {
        match self {
            Am => [9, 0, 4],
            F => [5, 9, 0],
            Dm => [2, 5, 9],
            E => [4, 8, 11],
            G => [7, 11, 2],
        }
    }
}

/// One chord per bar of the film.
const CHORDS: [Chord; TOTAL_BARS] = [
    Am, Am, F, Dm, E, // intro
    Am, F, Dm, E, Am, F, // glances
    Dm, E, E, // rain
    Am, Am, Am, // question (the drone's A)
    F, G, Am, E, // who
    Am, F, Dm, E, F, G, Am, Am, // card
];

// ── The lead ─────────────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq)]
enum Art {
    Plain,
    /// Bent up a whole step into the note.
    Bend,
    /// Bent up a step and a half.
    Wide,
    /// Slid in from a fourth below.
    Slide,
    /// Re-picked every 16th.
    Tremolo,
    /// Falls an octave over its last half second.
    Dive,
}
use Art::*;

/// (beat in bar, length in beats, midi, articulation).
type Line = &'static [(f32, f32, f32, Art)];

const M_AM: Line = &[
    (0.0, 0.5, 69.0, Plain),
    (0.5, 0.5, 72.0, Plain),
    (1.0, 1.0, 76.0, Bend),
    (2.0, 1.0, 72.0, Plain),
    (3.0, 1.0, 74.0, Plain),
];
const M_F: Line = &[
    (0.0, 1.0, 72.0, Plain),
    (1.0, 0.5, 69.0, Plain),
    (1.5, 0.5, 72.0, Plain),
    (2.0, 1.5, 77.0, Bend),
    (3.5, 0.5, 76.0, Plain),
];
const M_DM: Line = &[
    (0.0, 1.0, 74.0, Plain),
    (1.0, 0.5, 77.0, Plain),
    (1.5, 0.5, 76.0, Plain),
    (2.0, 1.0, 74.0, Plain),
    (3.0, 1.0, 72.0, Plain),
];
const M_E: Line = &[
    (0.0, 1.0, 71.0, Plain),
    (1.0, 1.0, 68.0, Slide),
    (2.0, 0.5, 71.0, Plain),
    (2.5, 0.5, 74.0, Plain),
    (3.0, 1.0, 76.0, Plain),
];
const M_AM_HIGH: Line = &[
    (0.0, 0.5, 81.0, Plain),
    (0.5, 0.5, 84.0, Plain),
    (1.0, 1.0, 88.0, Bend),
    (2.0, 1.0, 84.0, Plain),
    (3.0, 1.0, 86.0, Plain),
];
const M_F_HIGH: Line = &[
    (0.0, 1.0, 84.0, Plain),
    (1.0, 1.0, 81.0, Plain),
    (2.0, 2.0, 77.0, Bend),
];
const RAIN_DM: Line = &[(0.0, 2.0, 77.0, Tremolo), (2.0, 2.0, 81.0, Tremolo)];
const RAIN_E1: Line = &[(0.0, 4.0, 80.0, Wide)];
const RAIN_E2: Line = &[(0.0, 4.0, 83.0, Tremolo)];
const WHO_F: Line = &[
    (0.0, 1.0, 81.0, Plain),
    (1.0, 0.5, 84.0, Plain),
    (1.5, 0.5, 81.0, Plain),
    (2.0, 2.0, 77.0, Bend),
];
const WHO_G: Line = &[
    (0.0, 1.0, 86.0, Plain),
    (1.0, 0.5, 83.0, Plain),
    (1.5, 0.5, 86.0, Plain),
    (2.0, 2.0, 83.0, Bend),
];
const WHO_AM: Line = &[
    (0.0, 1.5, 88.0, Wide),
    (1.5, 0.5, 86.0, Plain),
    (2.0, 1.0, 84.0, Plain),
    (3.0, 1.0, 83.0, Plain),
];
const WHO_E: Line = &[
    (0.0, 1.0, 80.0, Plain),
    (1.0, 1.0, 83.0, Plain),
    (2.0, 2.0, 88.0, Dive),
];
const ANS_DM: Line = &[(0.0, 2.0, 77.0, Slide), (2.0, 2.0, 81.0, Plain)];
const ANS_E: Line = &[(0.0, 2.0, 80.0, Plain), (2.0, 2.0, 83.0, Bend)];
const ANS_F: Line = &[
    (0.0, 1.0, 81.0, Plain),
    (1.0, 1.0, 84.0, Plain),
    (2.0, 2.0, 84.0, Plain),
];
const ANS_G: Line = &[(0.0, 2.0, 83.0, Plain), (2.0, 2.0, 86.0, Bend)];
const ANS_END: Line = &[(0.0, 8.0, 81.0, Slide)];

/// (bar, line): the lead's part through the film.
const LEAD: [(usize, Line); 22] = [
    (5, M_AM),
    (6, M_F),
    (7, M_DM),
    (8, M_E),
    (9, M_AM_HIGH),
    (10, M_F_HIGH),
    (11, RAIN_DM),
    (12, RAIN_E1),
    (13, RAIN_E2),
    (17, WHO_F),
    (18, WHO_G),
    (19, WHO_AM),
    (20, WHO_E),
    (23, ANS_DM),
    (24, ANS_E),
    (25, ANS_F),
    (26, ANS_G),
    (27, ANS_END),
    // The intro's call: the motif's first three notes, far away on the
    // arp's bar, before anything else has a melody.
    (1, &[(2.0, 0.5, 69.0, Plain), (2.5, 0.5, 72.0, Plain)]),
    (1, &[(3.0, 1.0, 76.0, Bend)]),
    (3, &[(2.0, 0.5, 74.0, Plain), (2.5, 0.5, 77.0, Plain)]),
    (3, &[(3.0, 1.0, 81.0, Bend)]),
];

#[derive(Clone, Copy, Debug)]
struct LNote {
    start: f32,
    dur: f32,
    midi: f32,
    art: Art,
    vel: f32,
}

fn lead_notes() -> Vec<LNote> {
    let mut out: Vec<LNote> = LEAD
        .iter()
        .flat_map(|(bar, line)| {
            line.iter().map(move |&(beat, len, midi, art)| {
                let quiet = *bar < 5;
                LNote {
                    start: bars(*bar) + beat * BEAT,
                    dur: len * BEAT,
                    midi,
                    art,
                    vel: if quiet { 0.35 } else { 1.0 },
                }
            })
        })
        .collect();
    out.sort_by(|a, b| a.start.total_cmp(&b.start));
    out
}

// ── The score ────────────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug)]
struct Note {
    start: f32,
    dur: f32,
    midi: f32,
    vel: f32,
}

#[derive(Default)]
struct Events {
    kick: Vec<(f32, f32)>,
    snare: Vec<(f32, f32)>,
    hat: Vec<(f32, f32)>,
    open_hat: Vec<(f32, f32)>,
    crash: Vec<(f32, f32)>,
    heart: Vec<(f32, f32)>,
    pad: Vec<Note>,
    bass: Vec<Note>,
    stab: Vec<Note>,
    arp: Vec<Note>,
    bell: Vec<Note>,
}

fn is_drop(p: Part) -> bool {
    matches!(p, Part::Glances | Part::Rain | Part::Who)
}

fn score() -> Events {
    let mut e = Events::default();
    for bar in 0..TOTAL_BARS {
        let part = part_of_bar(bar);
        let chord = CHORDS[bar];
        let t0 = bars(bar);
        let last_two = bar + 2 >= TOTAL_BARS;
        if part == Part::Question {
            // A heartbeat at the top of each bar (scenes::question::HEART)
            // and a bell on each of the three bars, falling.
            for h in crate::scenes::question::HEART {
                e.heart.push((t0 + h, 1.0));
            }
            let bell = [76.0, 72.0, 71.0][bar - 14];
            e.bell.push(Note {
                start: t0 + 0.4,
                dur: 1.4,
                midi: bell,
                vel: 1.0,
            });
            continue;
        }

        // Pad: every bar but the question's.
        for m in chord.voicing() {
            e.pad.push(Note {
                start: t0,
                dur: BAR,
                midi: m,
                vel: if bar < 2 {
                    0.5 + 0.25 * bar as f32
                } else {
                    1.0
                },
            });
        }

        // Drums.
        let kick = match part {
            Part::Intro => bar >= 2,
            Part::Card => !last_two,
            _ => true,
        };
        if kick {
            for b in 0..4 {
                let vel = if part == Part::Intro { 0.7 } else { 1.0 };
                e.kick.push((t0 + b as f32 * BEAT, vel));
            }
        }
        let snare = is_drop(part) || (part == Part::Card && !last_two && bar >= 23);
        if snare {
            if part == Part::Rain && bar >= 12 {
                // The snare doubles, then rolls into the stop.
                let per = if bar == 12 { 8 } else { 16 };
                for s in 0..per {
                    let step = BAR / per as f32;
                    let vel = 0.45 + 0.55 * (s as f32 / per as f32);
                    e.snare.push((t0 + s as f32 * step, vel));
                }
            } else {
                e.snare.push((t0 + BEAT, 1.0));
                e.snare.push((t0 + 3.0 * BEAT, 1.0));
            }
        }
        if part == Part::Intro && bar == 4 {
            for s in 0..16 {
                let vel = 0.25 + 0.75 * (s as f32 / 15.0).powi(2);
                e.snare.push((t0 + s as f32 * STEP * 2.0, vel));
            }
        }
        let hats = match part {
            Part::Intro => bar >= 2,
            Part::Card => !last_two,
            _ => true,
        };
        if hats {
            for s in 0..16 {
                let accent = if s % 4 == 2 { 1.0 } else { 0.5 };
                // Sixteenths in the rain and under the name, eighths elsewhere.
                if part == Part::Rain || part == Part::Who || s % 2 == 0 {
                    e.hat.push((t0 + s as f32 * STEP, accent));
                }
                if s % 4 == 2 && (part == Part::Rain || part == Part::Glances) {
                    e.open_hat.push((t0 + s as f32 * STEP, 0.6));
                }
            }
        }
        if matches!(bar, 5 | 9 | 17 | 21) {
            e.crash.push((t0, 1.0));
        }

        // Bass: from bar 2, octave eighths in the drops, plain eighths
        // elsewhere, the root held under the cadence.
        if bar >= 2 {
            if last_two {
                e.bass.push(Note {
                    start: t0,
                    dur: BAR,
                    midi: chord.root(),
                    vel: 1.0,
                });
            } else {
                let per = if part == Part::Rain && bar == 13 {
                    16
                } else {
                    8
                };
                for s in 0..per {
                    let step = BAR / per as f32;
                    let up = is_drop(part) && s % 2 == 1;
                    e.bass.push(Note {
                        start: t0 + s as f32 * step,
                        dur: step * 0.8,
                        midi: chord.root() + if up { 12.0 } else { 0.0 },
                        vel: if s % 2 == 0 { 1.0 } else { 0.8 },
                    });
                }
            }
        }

        // Supersaw stabs, 3-3-2 against the kick, in the drops.
        if is_drop(part) && !(part == Part::Rain && bar == 13) {
            for s in [0usize, 3, 6, 8, 11, 14] {
                for m in chord.voicing().iter().skip(1) {
                    e.stab.push(Note {
                        start: t0 + s as f32 * STEP,
                        dur: STEP * 1.4,
                        midi: m + 12.0,
                        vel: if s == 0 { 1.0 } else { 0.75 },
                    });
                }
            }
        }

        // Arp: from bar 1, chord tones up two octaves in sixteenths (eighths
        // in the first bars), climbing a step each bar of the rain.
        if bar >= 1 && !last_two {
            let tones = chord.voicing();
            let per = if bar < 2 { 8 } else { 16 };
            let lift = if part == Part::Rain {
                12.0 * (bar - 11) as f32
            } else {
                0.0
            };
            for s in 0..per {
                let step = BAR / per as f32;
                let i = s % 8;
                let m = tones[i % 4] + 12.0 * (i / 4) as f32 + 12.0 + lift;
                e.arp.push(Note {
                    start: t0 + s as f32 * step,
                    dur: step * 0.7,
                    midi: m,
                    vel: if s % 4 == 0 { 1.0 } else { 0.65 },
                });
            }
        }
    }
    // The last note of the film: a bell on the final A.
    e.bell.push(Note {
        start: bars(TOTAL_BARS - 2),
        dur: 3.0,
        midi: 81.0,
        vel: 0.8,
    });
    e.bell.sort_by(|a, b| a.start.total_cmp(&b.start));
    e
}

// ── DSP building blocks ─────────────────────────────────────────────────────
struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// Topology-preserving state-variable filter.
#[derive(Default)]
struct Svf {
    ic1: f32,
    ic2: f32,
}
impl Svf {
    /// Returns (low, band, high).
    fn run(&mut self, x: f32, cutoff: f32, q: f32) -> (f32, f32, f32) {
        let g = (std::f32::consts::PI * cutoff.clamp(20.0, 18_000.0) / SAMPLE_RATE as f32).tan();
        let k = 1.0 / q;
        let a1 = 1.0 / (1.0 + g * (g + k));
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + g * a1 * v3;
        let v2 = self.ic2 + g * v1;
        self.ic1 = 2.0 * v1 - self.ic1;
        self.ic2 = 2.0 * v2 - self.ic2;
        (v2, v1, x - k * v1 - v2)
    }
}

struct Delay {
    buf: Vec<f32>,
    pos: usize,
}
impl Delay {
    fn new(seconds: f32) -> Self {
        Self {
            buf: vec![0.0; (seconds * SAMPLE_RATE as f32) as usize + 1],
            pos: 0,
        }
    }
    fn tap(&self) -> f32 {
        self.buf[self.pos]
    }
    fn push(&mut self, x: f32) {
        self.buf[self.pos] = x;
        self.pos = (self.pos + 1) % self.buf.len();
    }
    fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

/// Small Schroeder reverb: four combs into two allpasses per channel.
struct Reverb {
    combs: Vec<(Delay, f32)>,
    allpass: Vec<Delay>,
}
impl Reverb {
    fn new(spread: f32) -> Self {
        let combs = [0.0297, 0.0371, 0.0411, 0.0437]
            .iter()
            .map(|s| (Delay::new(s * spread * 1.6), 0.0))
            .collect();
        let allpass = [0.005, 0.0017]
            .iter()
            .map(|s| Delay::new(s * spread))
            .collect();
        Self { combs, allpass }
    }
    fn run(&mut self, x: f32, feedback: f32) -> f32 {
        let mut sum = 0.0;
        for (d, lp) in self.combs.iter_mut() {
            let y = d.tap();
            *lp += 0.35 * (y - *lp);
            d.push(x + *lp * feedback);
            sum += y;
        }
        let mut y = sum * 0.25;
        for d in self.allpass.iter_mut() {
            let b = d.tap();
            d.push(y + b * 0.5);
            y = b - y * 0.5;
        }
        y
    }
    /// Silence the tails at once (the stop before the question).
    fn clear(&mut self) {
        for (d, lp) in self.combs.iter_mut() {
            d.clear();
            *lp = 0.0;
        }
        for d in self.allpass.iter_mut() {
            d.clear();
        }
    }
}

fn saw(phase: f32) -> f32 {
    2.0 * (phase - phase.floor()) - 1.0
}

fn square(phase: f32) -> f32 {
    if phase - phase.floor() < 0.5 {
        1.0
    } else {
        -1.0
    }
}

/// Most recent event at or before t, tracked with a moving cursor.
struct Cursor(usize);
impl Cursor {
    fn last(&mut self, events: &[(f32, f32)], t: f32) -> Option<(f32, f32)> {
        while self.0 + 1 < events.len() && events[self.0 + 1].0 <= t {
            self.0 += 1;
        }
        events
            .get(self.0)
            .copied()
            .filter(|(et, _)| *et <= t)
            .map(|(et, v)| (t - et, v))
    }
}

/// Notes currently sounding (start <= t < end + release).
struct NoteCursor(usize);
impl NoteCursor {
    fn active<'a>(
        &mut self,
        notes: &'a [Note],
        t: f32,
        release: f32,
    ) -> impl Iterator<Item = &'a Note> {
        while self.0 < notes.len() && notes[self.0].start + notes[self.0].dur + release < t {
            self.0 += 1;
        }
        notes[self.0..]
            .iter()
            .take_while(move |n| n.start <= t)
            .filter(move |n| t < n.start + n.dur + release)
    }
}

fn adsr(age: f32, dur: f32, attack: f32, release: f32) -> f32 {
    if age < 0.0 {
        return 0.0;
    }
    let a = (age / attack).min(1.0);
    if age < dur {
        a
    } else {
        a * (1.0 - (age - dur) / release).max(0.0)
    }
}

/// The lead: one voice with continuous phase and a smoothed pitch, so it
/// can glide, bend and dive.
struct Lead {
    notes: Vec<LNote>,
    i: usize,
    phase: [f32; 3],
    pitch: f32,
    filter: Svf,
}

impl Lead {
    fn new(notes: Vec<LNote>) -> Self {
        Self {
            notes,
            i: 0,
            phase: [0.0; 3],
            pitch: 69.0,
            filter: Svf::default(),
        }
    }

    fn next(&mut self, t: f32, noise: f32) -> f32 {
        while self.i + 1 < self.notes.len() && self.notes[self.i + 1].start <= t {
            self.i += 1;
        }
        let Some(n) = self.notes.get(self.i).copied().filter(|n| n.start <= t) else {
            return 0.0;
        };
        let age = t - n.start;
        let release = 0.12;
        if age > n.dur + release {
            return 0.0;
        }
        let mut target = n.midi;
        match n.art {
            Bend => target -= 2.0 * (1.0 - (age / 0.14).min(1.0)),
            Wide => target -= 3.0 * (1.0 - (age / 0.22).min(1.0)),
            Slide => target -= 5.0 * (1.0 - (age / 0.10).min(1.0)),
            Dive => target -= 12.0 * ((age - (n.dur - 0.5)) / 0.5).clamp(0.0, 1.0).powi(2),
            Plain | Tremolo => {}
        }
        // Vibrato grows on held notes.
        let vib = ((age - 0.35) / 0.6).clamp(0.0, 1.0) * 0.28;
        target += vib * (TAU * 5.6 * age).sin();
        // Glide: quick into a fresh note, slow enough to hear on a bend.
        let k = if age < 0.004 { 0.6 } else { 0.012 };
        self.pitch += (target - self.pitch) * k;
        let f = hz(self.pitch);
        let sr = SAMPLE_RATE as f32;
        for (p, d) in self.phase.iter_mut().zip([1.0, 1.006, 0.5]) {
            *p = (*p + f * d / sr).fract();
        }
        let raw =
            saw(self.phase[0]) * 0.5 + saw(self.phase[1]) * 0.4 + square(self.phase[2]) * 0.25;
        let pick = if n.art == Tremolo {
            let a = age % STEP;
            0.55 + 0.45 * (-a * 30.0).exp()
        } else {
            1.0
        };
        let env = adsr(age, n.dur, 0.006, release) * pick;
        let picked = raw + noise * 0.3 * (-age * 60.0).exp();
        let driven = (picked * 2.2).tanh();
        let (lp, _, _) = self.filter.run(driven, 2600.0 + 900.0 * pick, 0.9);
        lp * env * n.vel
    }
}

// ── The render ───────────────────────────────────────────────────────────────
pub fn render() -> Vec<[f32; 2]> {
    let e = score();
    let sr = SAMPLE_RATE as f32;
    let total = (DURATION * sr) as usize;
    let mut out = Vec::with_capacity(total);

    let mut nz = Noise(0x1234_5678);
    let mut nz2 = Noise(0x9E37_79B9);
    let mut lead = Lead::new(lead_notes());
    let mut f = [(); 12].map(|_| Svf::default());
    let mut echo_l = Delay::new(BEAT * 0.75);
    let mut echo_r = Delay::new(BEAT * 0.75);
    let (mut verb_l, mut verb_r) = (Reverb::new(1.0), Reverb::new(1.07));
    let (mut qverb_l, mut qverb_r) = (Reverb::new(1.3), Reverb::new(1.37));
    let mut cur = [(); 7].map(|_| Cursor(0));
    let mut nc = [(); 5].map(|_| NoteCursor(0));
    let (q0, q1) = crate::timeline::span(Part::Question);
    let mut stopped = false;

    for i in 0..total {
        let t = i as f32 / sr;
        let bar = ((t / BAR) as usize).min(TOTAL_BARS - 1);
        let part = part_of_bar(bar);
        let in_question = (q0..q1).contains(&t);
        if in_question && !stopped && t - q0 >= 0.004 {
            // The stop: every tail cut once the band has faded out (4 ms).
            stopped = true;
            verb_l.clear();
            verb_r.clear();
            echo_l.clear();
            echo_r.clear();
        }

        // Kick, and the pump it drives on the pads, stabs and arp.
        let mut kick = 0.0;
        let mut pump = 1.0;
        if let Some((age, vel)) = cur[0].last(&e.kick, t) {
            if age < 0.45 {
                let f0 = 45.0 + 110.0 * (-age * 28.0).exp();
                kick = (TAU * f0 * age).sin() * (-age * 7.5).exp() * vel;
                kick += nz.next() * 0.15 * (-age * 300.0).exp();
            }
            pump = 0.35 + 0.65 * (age / 0.22).min(1.0);
        }
        let mut snare = 0.0;
        if let Some((age, vel)) = cur[1].last(&e.snare, t) {
            if age < 0.3 {
                let n = nz.next();
                let (_, bp, _) = f[0].run(n, 1900.0, 0.7);
                let tone = (TAU * 190.0 * age).sin() * (-age * 30.0).exp();
                snare = (bp * 1.6 * (-age * 16.0).exp() + tone * 0.5) * vel;
            }
        }
        let mut hat = 0.0;
        if let Some((age, vel)) = cur[2].last(&e.hat, t) {
            let (_, _, hp) = f[1].run(nz2.next(), 8500.0, 0.8);
            hat = hp * (-age * 90.0).exp() * vel * 0.5;
        }
        if let Some((age, vel)) = cur[3].last(&e.open_hat, t) {
            let (_, _, hp) = f[2].run(nz2.next(), 7000.0, 0.8);
            hat += hp * (-age * 12.0).exp() * vel * 0.35;
        }
        let mut crash = 0.0;
        if let Some((age, vel)) = cur[4].last(&e.crash, t) {
            let (_, _, hp) = f[3].run(nz.next(), 5200.0, 0.6);
            crash = hp * (-age * 1.7).exp() * vel * 0.35;
        }

        // Pad: two detuned saws per voice, slow attack.
        let mut pad = 0.0;
        for n in nc[0].active(&e.pad, t, 0.4) {
            let age = t - n.start;
            let fq = hz(n.midi);
            let v = saw(fq * age) + saw(fq * 1.007 * age + 0.31);
            pad += v * adsr(age, n.dur, 0.25, 0.4) * n.vel;
        }
        let open = match part {
            Part::Intro => 500.0 + 1800.0 * (t / bars(5)).powi(2),
            Part::Card => 2200.0,
            _ => 1700.0,
        };
        let (pad, _, _) = f[4].run(pad * 0.11, open, 0.8);

        // Bass: saw and a sub an octave down.
        let mut bass = 0.0;
        for n in nc[1].active(&e.bass, t, 0.05) {
            let age = t - n.start;
            let fq = hz(n.midi);
            let v = saw(fq * age) * 0.6 + (TAU * fq * 0.5 * age).sin() * 0.7;
            bass += v * adsr(age, n.dur, 0.004, 0.05) * n.vel;
        }
        let (bass, _, _) = f[5].run(bass, 700.0 + 500.0 * pump, 1.1);

        // Stabs: seven saws per note, a short pluck.
        let mut stab = 0.0;
        for n in nc[2].active(&e.stab, t, 0.08) {
            let age = t - n.start;
            let fq = hz(n.midi);
            let mut v = 0.0;
            for k in 0..7 {
                let d = 1.0 + (k as f32 - 3.0) * 0.0045;
                v += saw(fq * d * age + k as f32 * 0.13);
            }
            stab += v / 7.0 * adsr(age, n.dur, 0.003, 0.08) * (-age * 4.0).exp() * n.vel;
        }
        let (stab, _, _) = f[6].run(stab * 0.5, 3400.0, 0.9);

        // Arp: a thin pulse.
        let mut arp = 0.0;
        for n in nc[3].active(&e.arp, t, 0.06) {
            let age = t - n.start;
            let ph = hz(n.midi) * age;
            let v = if ph.fract() < 0.3 { 1.0 } else { -0.43 };
            arp += v * adsr(age, n.dur, 0.002, 0.06) * (-age * 9.0).exp() * n.vel;
        }
        let arp_open = if part == Part::Intro {
            900.0 + 2600.0 * (t / bars(5))
        } else {
            3800.0
        };
        let (arp, _, _) = f[7].run(arp * 0.22, arp_open, 1.2);

        // The question's layer: the drone, the heartbeat, the bells.
        let mut q = 0.0;
        if in_question {
            let age = t - q0;
            let drone = (TAU * hz(33.0) * age).sin() * 0.5 + (TAU * hz(45.0) * age).sin() * 0.12;
            q += drone * (age / 1.2).min(1.0) * 0.16;
            if let Some((age, vel)) = cur[5].last(&e.heart, t) {
                if age < 0.4 {
                    let f0 = 38.0 + 40.0 * (-age * 20.0).exp();
                    q += (TAU * f0 * age).sin() * (-age * 9.0).exp() * vel * 0.35;
                }
            }
            // The reversed swell into the drop.
            let to = q1 - t;
            if to < BAR {
                let (_, _, hp) = f[8].run(nz.next(), 3000.0, 0.7);
                q += hp * ((BAR - to) / BAR).powi(3) * 0.5;
            }
        }
        let mut bell = 0.0;
        for n in nc[4].active(&e.bell, t, 2.5) {
            let age = t - n.start;
            let fq = hz(n.midi);
            let index = 2.4 * (-age * 3.0).exp();
            let m = (TAU * fq * 3.5 * age).sin() * index;
            bell += (TAU * fq * age + m).sin() * (-age * 1.6).exp() * n.vel;
        }

        // The riser across the rain, and the one into the drop.
        let mut riser = 0.0;
        let rise =
            |from: f32, to: f32| ((t - from) / (to - from)).clamp(0.0, 1.0) * (t < to) as u8 as f32;
        let r = rise(bars(11), bars(14)).max(rise(bars(3), bars(5)));
        if r > 0.0 {
            let (_, bp, _) = f[9].run(nz2.next(), 300.0 + 6000.0 * r * r, 2.0);
            riser = bp * r * r * 0.6;
        }

        let lead_v = lead.next(t, nz.next()) * 0.32;

        // Echo on the arp and lead, ping-pong.
        let el = echo_l.tap();
        let er = echo_r.tap();
        echo_l.push(arp * 0.5 + lead_v * 0.25 + er * 0.42);
        echo_r.push(el * 0.85);

        let send = snare * 0.5 + pad * 0.3 + lead_v * 0.3 + stab * 0.2 + bell * 0.0;
        let rl = verb_l.run(send, 0.82);
        let rr = verb_r.run(send, 0.82);
        let qsend = bell * 0.35 + q * 0.08;
        let ql = qverb_l.run(qsend, 0.88);
        let qr = qverb_r.run(qsend, 0.88);

        let center = kick * 0.95 + snare * 0.55 + bass * 0.55 + lead_v + q * 0.8;
        let mut l = center
            + (pad * 0.9 + stab * 0.75) * pump
            + arp * 0.55 * pump
            + hat * 0.8
            + crash
            + riser
            + bell * 0.25
            + el * 0.4
            + rl * 0.5
            + ql * 0.7;
        let mut rgt = center
            + (pad * 0.9 + stab * 0.75) * pump
            + arp * 0.35 * pump
            + hat * 0.6
            + crash * 0.9
            + riser
            + bell * 0.25
            + er * 0.4
            + rr * 0.5
            + qr * 0.7;
        if in_question {
            // Nothing of the band reaches the question: it is gone within
            // 4 ms of the bar line (no click), and only the question's
            // layer plays.
            let gate = (1.0 - (t - q0) / 0.004).max(0.0);
            l = l * gate + q * 0.8 + bell * 0.14 + ql * 0.6;
            rgt = rgt * gate + q * 0.8 + bell * 0.14 + qr * 0.6;
        }
        let fade = ((DURATION - t) / 1.5).clamp(0.0, 1.0);
        out.push([soft_clip(l * 0.55) * fade, soft_clip(rgt * 0.55) * fade]);
    }
    normalise(&mut out, 0.7);
    out
}

fn soft_clip(x: f32) -> f32 {
    x.tanh() * 0.95
}

/// Scale the whole track so its peak sits at `peak` (AAC overshoots a
/// hotter mix).
fn normalise(out: &mut [[f32; 2]], peak: f32) {
    let max = out
        .iter()
        .flat_map(|s| s.iter())
        .fold(0.0f32, |m, v| m.max(v.abs()));
    if max > 0.0 {
        let k = peak / max;
        for s in out.iter_mut() {
            s[0] *= k;
            s[1] *= k;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pc(m: f32) -> i32 {
        (m.round() as i32).rem_euclid(12)
    }

    /// A minor; G# only over E, G natural only over G.
    fn allowed(chord: Chord) -> Vec<i32> {
        let mut s = vec![9, 11, 0, 2, 4, 5];
        match chord {
            E => s.push(8),
            G => s.push(7),
            _ => {}
        }
        s
    }

    #[test]
    fn every_pitch_belongs_to_its_bars_scale() {
        let e = score();
        for n in e.pad.iter().chain(&e.bass).chain(&e.stab).chain(&e.arp) {
            let chord = CHORDS[(n.start / BAR) as usize];
            assert!(
                allowed(chord).contains(&pc(n.midi)),
                "{} at {:.2}s over {chord:?}",
                n.midi,
                n.start
            );
        }
        for n in lead_notes() {
            let chord = CHORDS[(n.start / BAR) as usize];
            assert!(
                allowed(chord).contains(&pc(n.midi)),
                "lead {} at {:.2}s",
                n.midi,
                n.start
            );
        }
    }

    /// The lead sits on its chord: chord tones on beats one and three.
    #[test]
    fn the_lead_lands_on_chord_tones() {
        for n in lead_notes() {
            let beat = (n.start % BAR) / BEAT;
            if beat.fract().abs() < 1e-3 && (beat.round() as i32) % 2 == 0 {
                let chord = CHORDS[(n.start / BAR) as usize];
                assert!(
                    chord.tones().contains(&pc(n.midi)),
                    "{} on beat {} over {chord:?}",
                    n.midi,
                    beat + 1.0
                );
            }
        }
    }

    /// The band stops dead on the question's bar line and comes back on
    /// the who's; nothing of it plays in between.
    #[test]
    fn the_band_stops_for_the_question() {
        let e = score();
        let (q0, q1) = crate::timeline::span(Part::Question);
        let inside = |t: f32| (q0..q1).contains(&t);
        assert!(e.kick.iter().all(|(t, _)| !inside(*t)));
        assert!(e.snare.iter().all(|(t, _)| !inside(*t)));
        assert!(e.pad.iter().all(|n| n.start + n.dur <= q0 || n.start >= q1));
        assert!(e
            .bass
            .iter()
            .all(|n| n.start + n.dur <= q0 || n.start >= q1));
        assert!(lead_notes()
            .iter()
            .all(|n| n.start + n.dur <= q0 || n.start >= q1));
        assert!(
            e.kick.iter().any(|(t, _)| *t == q1),
            "no downbeat on the return"
        );
    }
}
