// One clock for picture and sound: 120 BPM, so one bar is two seconds. The
// film is six parts, each on a bar line; the song reads the same table, so
// the drop lands where the first app appears, the music stops dead where
// the question is asked, and the cadence closes under the end card.
pub const BPM: f32 = 120.0;
pub const BEAT: f32 = 60.0 / BPM;
pub const BAR: f32 = BEAT * 4.0;
pub const STEP: f32 = BEAT / 4.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The warp out of the dark, the mark drawing itself.
    Intro,
    /// Five SolverForge apps solving, one glance each.
    Glances,
    /// Generated code pouring down: the agents' claim.
    Rain,
    /// The music stops; the question.
    Question,
    /// Who is giving the talk.
    Who,
    /// Title, time, where to register.
    Card,
}

/// (first bar, end bar, part).
pub const PARTS: [(usize, usize, Part); 6] = [
    (0, 5, Part::Intro),
    (5, 11, Part::Glances),
    (11, 14, Part::Rain),
    (14, 17, Part::Question),
    (17, 21, Part::Who),
    (21, 29, Part::Card),
];

pub const TOTAL_BARS: usize = PARTS[PARTS.len() - 1].1;
pub const DURATION: f32 = TOTAL_BARS as f32 * BAR;

pub const fn bars(b: usize) -> f32 {
    b as f32 * BAR
}

/// Start and end of a part, in seconds.
pub const fn span(part: Part) -> (f32, f32) {
    let mut i = 0;
    while i < PARTS.len() {
        if PARTS[i].2 as u8 == part as u8 {
            return (bars(PARTS[i].0), bars(PARTS[i].1));
        }
        i += 1;
    }
    panic!("no such part");
}

#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub part: Part,
    /// Seconds since the part started, and its length.
    pub local: f32,
    pub len: f32,
}

pub fn now(t: f32) -> Now {
    let (a, b, part) = PARTS
        .iter()
        .find(|(_, end, _)| t < bars(*end))
        .copied()
        .unwrap_or(PARTS[PARTS.len() - 1]);
    Now {
        part,
        local: t - bars(a),
        len: bars(b) - bars(a),
    }
}

/// The part that owns bar `bar`.
pub fn part_of_bar(bar: usize) -> Part {
    PARTS
        .iter()
        .find(|(a, b, _)| (*a..*b).contains(&bar))
        .map_or(PARTS[PARTS.len() - 1].2, |p| p.2)
}

/// Next part start after t (for SPACE), wrapping to 0.
pub fn next_boundary(t: f32) -> f32 {
    PARTS
        .iter()
        .map(|(a, _, _)| bars(*a))
        .find(|start| *start > t + 0.25)
        .unwrap_or(0.0)
}

pub fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// Stable 0..1 hash.
pub fn hash(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x85EB_CA6B;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7FEB_352D);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846C_A68B);
    x ^= x >> 16;
    x as f32 / u32::MAX as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_tile_the_film_without_gaps() {
        assert_eq!(PARTS[0].0, 0);
        for w in PARTS.windows(2) {
            assert_eq!(w[0].1, w[1].0, "parts leave a gap");
        }
        assert_eq!(DURATION, 58.0);
    }

    #[test]
    fn now_finds_each_part() {
        assert_eq!(now(0.0).part, Part::Intro);
        assert_eq!(now(10.0).part, Part::Glances);
        assert_eq!(now(27.99).part, Part::Rain);
        assert_eq!(now(28.0).part, Part::Question);
        assert_eq!(now(57.9).part, Part::Card);
        assert_eq!(part_of_bar(14), Part::Question);
    }
}
