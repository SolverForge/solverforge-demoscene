```
 ███████╗ ██████╗ ██╗    ██╗   ██╗███████╗██████╗ ███████╗ ██████╗ ██████╗  ██████╗ ███████╗
 ██╔════╝██╔═══██╗██║    ██║   ██║██╔════╝██╔══██╗██╔════╝██╔═══██╗██╔══██╗██╔════╝ ██╔════╝
 ███████╗██║   ██║██║    ██║   ██║█████╗  ██████╔╝█████╗  ██║   ██║██████╔╝██║  ███╗█████╗
 ╚════██║██║   ██║██║    ╚██╗ ██╔╝██╔══╝  ██╔══██╗██╔══╝  ██║   ██║██╔══██╗██║   ██║██╔══╝
 ███████║╚██████╔╝███████╗╚████╔╝ ███████╗██║  ██║██║     ╚██████╔╝██║  ██║╚██████╔╝███████╗
 ╚══════╝ ╚═════╝ ╚══════╝ ╚═══╝  ╚══════╝╚═╝  ╚═╝╚═╝      ╚═════╝ ╚═╝  ╚═╝ ╚═════╝ ╚══════╝

 ██████╗ ███████╗███╗   ███╗ ██████╗ ███████╗ ██████╗███████╗███╗   ██╗███████╗
 ██╔══██╗██╔════╝████╗ ████║██╔═══██╗██╔════╝██╔════╝██╔════╝████╗  ██║██╔════╝
 ██║  ██║█████╗  ██╔████╔██║██║   ██║███████╗██║     █████╗  ██╔██╗ ██║█████╗
 ██║  ██║██╔══╝  ██║╚██╔╝██║██║   ██║╚════██║██║     ██╔══╝  ██║╚██╗██║██╔══╝
 ██████╔╝███████╗██║ ╚═╝ ██║╚██████╔╝███████║╚██████╗███████╗██║ ╚████║███████╗
 ╚═════╝ ╚══════╝╚═╝     ╚═╝ ╚═════╝ ╚══════╝ ╚═════╝╚══════╝╚═╝  ╚═══╝╚══════╝
```

**Demoscene intros for SolverForge products. Coded in Rust. No JavaScript was harmed.**

---

## What Is This

Audiovisual demos in the tradition of the Amiga/PC demoscene -- built to showcase [SolverForge](https://solverforge.com) products. Pure Rust. Software-rendered. Procedural audio. No external assets. No GPU. One binary per demo.

## Demos

| Directory | Product | Duration | Status |
|---|---|---|---|
| [`planner123_01/`](planner123_01/) | [Planner123]() | 84s | Complete |
| [`serio_01/`](serio_01/) | [SERIO](https://crates.io/crates/solverforge-scoring) -- planets on orbits | 112s | Complete |
| [`serio_02/`](serio_02/) | [SERIO](https://crates.io/crates/solverforge-scoring) -- planets that sing | 166s | Complete |
| [`screensaver_03/`](screensaver_03/) | SolverForge Sway Screensaver | Endless / 30s render preset | Complete |
| [`splice_04/`](splice_04/) | Route Splice 04 -- list variables | 148s | Complete |
| [`hammer_05/`](hammer_05/) | SolverForge -- the Serio and the forge, textmode on glyphfx | 107s | Complete |
| [`planner123_06/`](planner123_06/) | [Planner123](https://github.com/blackopsrepl/Planner123) -- the demo runs inside the app, textmode on ratatui | 107s | Complete |
| [`studio_07/`](studio_07/) | [Vittorio Distefano](https://vdistefano.studio) -- who he is and the four ways to work with him | 136s | Complete |
| [`portrait_08/`](portrait_08/) | [Vittorio Distefano](https://vdistefano.studio) -- the person: guitar, worlds, hard problems, home; a vertical 9:16 reel | 140s | Complete |
| [`hermes_09/`](hermes_09/) | [SolverForge Planner](https://github.com/blackopsrepl/hermes-solverforge-planner) -- a solved week around a live Desktop take, for the Hermes Plugin Hackathon | 84s | Complete |
| [`routing_10/`](routing_10/) | [SolverForge Routing](https://github.com/blackopsrepl/hermes-solverforge-routing) -- a solved loop around a live Desktop take, for the Hermes Plugin Hackathon | 88s | Complete |
| [`forge_11/`](forge_11/) | SolverForge -- a real agent session replayed: describe, generate, solve on the laptop, repair the running solve; textmode on glyphfx | 3:32 | Complete |
| [`workbench_12/`](workbench_12/) | [SolverForge Workbench](https://github.com/blackopsrepl/hermes-solverforge-workbench) -- the plugin's models land one per beat, then a narrated Desktop take of the whole plugin | 3:14 | Complete |
| [`roster_13/`](roster_13/) | [SolverForge Workbench](https://github.com/blackopsrepl/hermes-solverforge-workbench) -- who covers Thursday? A hospital month planned and replanned live in Hermes, with Cordelia taking the call | 2:06 | Complete |
| [`valbondione_14/`](valbondione_14/) | SolverForge -- a wordless night on the Serio: Cordelia and Victor walk from Valbondione past the falls, the mine and the lake to a campfire and the dawn, with an original score | 3:07 | Complete |
| [`o4a_15/`](o4a_15/) | SolverForge -- the invitation to the Optimization4All talk: five real apps solving, the question the talk asks, and Friday's time and place | 0:58 | Complete |

Each demo is a standalone Rust crate. See the README inside each directory for details on scenes, architecture, controls, and rendering.

Text effects come from one vendored copy of [glyphfx](https://github.com/blackopsrepl/glyphfx) in `vendor/glyphfx`, built and wrapped for every demo by `vendor/demofx` (glyphfx clips as text cells, the 8x8 font, timed story cards). `vendor/demofx` also draws the SolverForge logo for every demo, from the brand SVG. Demos that use it need a C compiler.

Each demo keeps its vertical 9:16 social cover in `docs/social/`: a deterministic HTML source and its 1080x1920 PNG render.

### Updating glyphfx

Run `./scripts/update-glyphfx.sh v0.7.0` with the upstream release tag you want.
The script refreshes `vendor/glyphfx` with the C sources, `LICENSE`, `NOTICE`,
and `VERSION`, leaving out the CLI entry point. It refuses to overwrite local
changes in that directory. Review `git diff -- vendor/glyphfx` and run
`cargo test --manifest-path vendor/demofx/Cargo.toml` after updating.
Normal builds use the checked-in snapshot and do not fetch glyphfx.

## Quick Start

Each demo has its own Makefile. `cd` into a demo directory and run:

```bash
cd planner123_01
make run          # build and launch (opens a window, plays audio)
make render       # render to MP4 via ffmpeg
make help         # see all targets
```

For the sway screensaver:

```bash
cd screensaver_03
cargo install --path .            # or cargo build --release
solverforge-screensaver
```

## System Requirements

**Build:**
- Rust toolchain (stable, edition 2021)
- A C linker (for native dependencies)

**Runtime (windowed):**
- X11 or Wayland (minifb needs a display server)
- Audio output (ALSA, PulseAudio, or PipeWire)

**Runtime (headless render):**
- ffmpeg with libx264 support

On Debian/Ubuntu:
```bash
sudo apt install build-essential libasound2-dev libx11-dev libxkbcommon-dev ffmpeg
```

On Fedora:
```bash
sudo dnf install alsa-lib-devel libX11-devel libxkbcommon-devel ffmpeg
```

On Arch:
```bash
sudo pacman -S alsa-lib libx11 libxkbcommon ffmpeg
```

## About the Demoscene

The [demoscene](https://en.wikipedia.org/wiki/Demoscene) is a computer art subculture that produces audiovisual programs as real-time art. Originating on the Amiga and Commodore 64 in the late 1980s, it emphasizes pushing hardware to its limits through clever programming. In 2021, UNESCO recognized the demoscene as intangible cultural heritage.

This project carries that tradition forward in Rust: every pixel software-rendered, every sample synthesized, no external assets, no GPU abstraction layers. Just code and math.

## License

MIT -- see [LICENSE](LICENSE).

**SOLVERFORGE // BUILT IN ITALY // GREETS TO ALL OPTIMIZATION HACKERS**
