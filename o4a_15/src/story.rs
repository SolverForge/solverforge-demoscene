// The film's words, all in one table. Each text is up alone, long enough
// to read (demofx refuses a shorter window), and timed to the part it
// belongs to. The glance labels under the apps are glances, not reads:
// they are drawn by scenes/glances.rs on the cuts.
use demofx::{card, CardSpec, Cards, Place};

use crate::timeline::{span, Part, DURATION};

const BEAM: &[&str] = &["--final-gradient-stops", "10b981", "50fc00", "e8ffd6"];
const LIME: &[&str] = &["--final-gradient-stops", "50fc00", "e8ffd6"];
const GREEN: &[&str] = &["--final-gradient-stops", "34d399", "ecfdf5"];
const PAPER: &[&str] = &["--final-gradient-stops", "a7f3d0", "ffffff"];

const INTRO: (f32, f32) = span(Part::Intro);
const GLANCES: (f32, f32) = span(Part::Glances);
const RAIN: (f32, f32) = span(Part::Rain);
const QUESTION: (f32, f32) = span(Part::Question);
const WHO: (f32, f32) = span(Part::Who);
const CARD: (f32, f32) = span(Part::Card);
/// End-card texts stay up past the last frame: the film ends on them.
const HOLD: f32 = DURATION + 1.0;

/// The community's name, shifted right of centre: the Optimization4All
/// mark stands to its left (scenes/card.rs), and the two centre together.
pub const COMMUNITY: Place = Place::new(124, 248, 1796, 20, 36);
/// When the community's name comes in.
pub const COMMUNITY_AT: f32 = CARD.0 + 0.3;

/// The talk as Optimization4All announces it (abstract.md).
pub const TITLE: &str =
    "How to solve any planning problem in Rust,\nwith SolverForge and AI Agents";
/// Friday 11 December 2026, 15:00 UTC on the Zoom registration page.
pub const WHEN: &str = "16:00 CET  /  15:00 UTC  /  10:00 ET";

pub static CARDS: [CardSpec; 12] = [
    card(
        INTRO.0 + 5.2,
        INTRO.1 - 0.4,
        "SOLVERFORGE",
        "beams",
        BEAM,
        Place::new(0, 742, 1920, 40, 72),
    ),
    card(
        GLANCES.0 + 0.2,
        GLANCES.1 - 0.2,
        "ANY PLANNING PROBLEM",
        "beams",
        BEAM,
        Place::new(0, 30, 1920, 36, 64),
    ),
    card(
        RAIN.0 + 0.05,
        RAIN.1 - 0.01,
        "Coding agents can now write a working\noptimizer in a few prompts.",
        "decrypt",
        GREEN,
        Place::new(0, 478, 1920, 34, 62),
    ),
    card(
        QUESTION.0 + 0.4,
        QUESTION.1 - 0.05,
        "If code is that cheap,\nwhat's left for us?",
        "decrypt",
        PAPER,
        Place::new(0, 444, 1920, 52, 96),
    ),
    card(
        WHO.0 + 0.3,
        WHO.1 - 0.1,
        "VITTORIO DISTEFANO",
        "beams",
        BEAM,
        Place::new(0, 372, 1920, 56, 100),
    ),
    card(
        WHO.0 + 1.2,
        WHO.1 - 0.1,
        "Self-taught. Wrote SolverForge from scratch, in Rust.",
        "decrypt",
        GREEN,
        Place::new(0, 520, 1920, 26, 48),
    ),
    card(
        COMMUNITY_AT,
        HOLD,
        "OPTIMIZATION4ALL COMMUNITY CONNECT",
        "decrypt",
        GREEN,
        COMMUNITY,
    ),
    card(
        CARD.0 + 0.8,
        HOLD,
        TITLE,
        "beams",
        BEAM,
        Place::new(0, 312, 1920, 30, 56),
    ),
    card(
        CARD.0 + 1.8,
        HOLD,
        "VITTORIO DISTEFANO",
        "decrypt",
        LIME,
        Place::new(0, 460, 1920, 22, 40),
    ),
    card(
        CARD.0 + 2.6,
        HOLD,
        "FRIDAY 11 DECEMBER",
        "beams",
        BEAM,
        Place::new(0, 556, 1920, 44, 80),
    ),
    card(
        CARD.0 + 3.2,
        HOLD,
        WHEN,
        "decrypt",
        PAPER,
        Place::new(0, 660, 1920, 28, 50),
    ),
    card(
        CARD.0 + 4.0,
        HOLD,
        "Free on Zoom. Registration link in the post.",
        "decrypt",
        GREEN,
        Place::new(0, 780, 1920, 22, 40),
    ),
];

pub fn cards() -> Cards {
    Cards::new(&CARDS, 15)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// demofx refuses a card too short to read or too wide for its place.
    #[test]
    fn every_card_can_be_read() {
        cards();
    }

    /// Reads never overlap, except the end card's lines, which stack into
    /// one card, and the name over its line in the who part.
    #[test]
    fn one_read_at_a_time_before_the_end_card() {
        let reads: Vec<_> = CARDS.iter().filter(|c| c.from < CARD.0).collect();
        for w in reads.windows(2) {
            let same_part = (w[0].from >= WHO.0) && (w[1].from >= WHO.0);
            assert!(
                same_part || w[0].to <= w[1].from,
                "{} overlaps {}",
                w[0].text,
                w[1].text
            );
        }
    }

    /// No "a solver": the film says SolverForge.
    #[test]
    fn the_words_name_solverforge() {
        for c in CARDS.iter() {
            assert!(!c.text.to_lowercase().contains("a solver"), "{}", c.text);
        }
    }
}
