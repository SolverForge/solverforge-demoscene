# O4A_15

The invitation to the Optimization4All Community Connect talk, *How to solve
any planning problem in Rust, with SolverForge and AI Agents*, on Friday 11
December 2026 at 16:00 CET. 1920x1080, 60 fps, 29 bars at 120 BPM (58 s).

The film asks the talk's question and leaves the answer for Friday.

- **Intro (5 bars).** Stars begin to move out of the dark; the SolverForge
  mark draws itself and the name beams in under it. On the last bar the
  stars stretch into a warp and the camera flies through the mark.
- **Glances (6 bars).** "Any planning problem", shown: five real SolverForge
  apps from solverforge-usecases, recorded with seshat as they solve, one per
  cut on the beat (nurse rosters, fleet maintenance, warehouse picking, school
  timetables, field-service routes around Bergamo). Each goes from the
  unsolved plan to the solved one in a lit panel over raster bars, with a
  slice glitch on the cut and the domain decrypting under it. The reel is
  pasted after the phosphor finish, so the apps reach the screen as recorded.
- **Rain (3 bars).** The panel closes into a line and generated code pours
  out of it, faster and denser each beat: "Coding agents can now write a
  working optimizer in a few prompts."
- **Question (3 bars).** The music stops dead on the bar line and the code
  freezes, drained of colour: "If code is that cheap, what's left for us?"
  A heartbeat of light under each bar; on the last one the stars return.
- **Who (4 bars).** The drop again: raster bars over a synthwave floor, the
  speaker's name and one line about him.
- **End card (8 bars).** The mark, the community, the title, the speaker,
  the day, the hour in three zones and how to come, held to the last frame.
  The community's name carries the Optimization4All mark, the organiser's own
  symbol from optimization4all.com (`assets/o4a-mark.pam`, `src/o4a.rs`),
  used only to name the event.

The soundtrack is written for the film (`src/audio/song.rs`): A minor,
harmonic at the dominant, one part per part of the picture. Its lead motif
climbs to a bent fifth and steps back; the band stops for the question with
every reverb tail cut, leaving a low drone, a heartbeat and three falling
bells, and returns on the downbeat of the name.

## Run

```
make run                         # the window, with the reel if present
make render                      # o4a_15.mp4, FOOTAGE=path/to/cut.mp4
./target/release/o4a-15-demo --stills 11,25,31,50 --out target/stills
```

SPACE skips to the next part. Without the reel the panel shows a dark grid.

The cover is `docs/social/o4a_15-cover-1080x1920.png` (source
`cover-9x16.html`).
