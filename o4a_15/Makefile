# ═══════════════════════════════════════════════════════════════════════════════
#  O4A_15
#
#  THE INVITATION TO THE OPTIMIZATION4ALL TALK, FRIDAY 11 DECEMBER 2026.
#  FOOTAGE=path/to/cut.mp4 lays the glance reel (five SolverForge apps
#  solving, recorded by seshat) into its panel.
# ═══════════════════════════════════════════════════════════════════════════════

.PHONY: help build run render render-gif clean check clippy loc

DEMO          := o4a-15-demo
CARGO_FLAGS   := --release
RENDER_W      := 1920
RENDER_H      := 1080
RENDER_FPS    := 60
RENDER_SECS   := 58
RENDER_OUT    := o4a_15.mp4
RENDER_GIF    := o4a_15.gif
AUDIO_OUT     := target/demo_audio.wav
FOOTAGE       ?= $(HOME)/Pictures/solverforge/o4a_15/production/cut.mp4
FOOTAGE_FLAG  := $(if $(FOOTAGE),--footage $(FOOTAGE))
FFMPEG_VCODEC := libx264
FFMPEG_CRF    := 18
FFMPEG_PRESET := slow

help: ## Show this help
	@echo ""
	@echo "  O4A_15 // OPTIMIZATION4ALL, FRIDAY"
	@echo ""
	@echo "  make build         Build release binary"
	@echo "  make run           Build and run the demo"
	@echo "  make render        Render MP4 with audio via ffmpeg"
	@echo "  make render-gif    Render GIF via ffmpeg"
	@echo "  make clean         Remove build artifacts + output"
	@echo "  make check         Run cargo check"
	@echo "  make clippy        Run clippy lints"
	@echo "  make loc           Count lines of Rust source"
	@echo ""
	@echo "  CONTROLS:  ESC = quit   SPACE = next section"
	@echo ""

build: ## Build release binary
	cargo build $(CARGO_FLAGS)

run: ## Build and run the demo in a window
	cargo run $(CARGO_FLAGS) -- $(FOOTAGE_FLAG)

render: ## Render headless to MP4 via ffmpeg (with audio)
	@command -v ffmpeg >/dev/null 2>&1 || { echo "ERROR: ffmpeg not found. Install it first."; exit 1; }
	@# The soundtrack is written whole first: ffmpeg reads it alongside the
	@# frames, and with -shortest a WAV still being written would cut the video.
	cargo run $(CARGO_FLAGS) -- --wav $(RENDER_SECS)
	cargo run $(CARGO_FLAGS) -- --render $(RENDER_SECS) $(FOOTAGE_FLAG) | \
		ffmpeg -y \
			-f rawvideo \
			-pixel_format bgr24 \
			-video_size $(RENDER_W)x$(RENDER_H) \
			-framerate $(RENDER_FPS) \
			-i - \
			-i $(AUDIO_OUT) \
			-c:v $(FFMPEG_VCODEC) \
			-c:a aac -b:a 192k \
			-crf $(FFMPEG_CRF) \
			-preset $(FFMPEG_PRESET) \
			-pix_fmt yuv420p \
			-movflags +faststart \
			-shortest \
			$(RENDER_OUT)
	@rm -f $(AUDIO_OUT)
	@ls -lh $(RENDER_OUT)

render-gif: ## Render headless to GIF (lower fps, palette-quantized)
	@command -v ffmpeg >/dev/null 2>&1 || { echo "ERROR: ffmpeg not found. Install it first."; exit 1; }
	cargo run $(CARGO_FLAGS) -- --render $(RENDER_SECS) $(FOOTAGE_FLAG) | \
		ffmpeg -y \
			-f rawvideo \
			-pixel_format bgr24 \
			-video_size $(RENDER_W)x$(RENDER_H) \
			-framerate $(RENDER_FPS) \
			-i - \
			-vf "fps=15,scale=640:-1:flags=lanczos,split[s0][s1];[s0]palettegen=max_colors=128[p];[s1][p]paletteuse=dither=bayer" \
			$(RENDER_GIF)
	@rm -f $(AUDIO_OUT)
	@ls -lh $(RENDER_GIF)

clean: ## Remove build artifacts and rendered output
	cargo clean
	@rm -f $(RENDER_OUT) $(RENDER_GIF) $(AUDIO_OUT)

check: ## Run cargo check
	cargo check $(CARGO_FLAGS)

clippy: ## Run clippy lints
	cargo clippy $(CARGO_FLAGS) -- -W clippy::all

loc: ## Count lines of Rust source
	@find src -name '*.rs' | sort | xargs wc -l
