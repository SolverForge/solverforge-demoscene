// The glance reel (the production's cut.mp4: five SolverForge apps solving,
// recorded by seshat, already cut to the film clock and scaled to the
// panel), decoded by ffmpeg frame by frame as the demo asks for them. Frame
// 0 of the reel is film time REEL_FROM. Without a reel the panel shows a
// dark grid, so the demo still runs on its own.
use std::io::Read;
use std::process::{Child, ChildStdout, Command, Stdio};

use crate::gfx::{Frame, W};
use crate::scenes::glances::{PANEL, REEL_FROM};

const PW: usize = PANEL.2 as usize;
const PH: usize = PANEL.3 as usize;

pub struct Footage {
    child: Option<(Child, ChildStdout)>,
    path: Option<String>,
    /// Index of the frame in `px`, if any.
    at: Option<usize>,
    buf: Vec<u8>,
    px: Vec<u32>,
}

impl Footage {
    pub fn open(path: Option<String>) -> Self {
        Self {
            child: None,
            path,
            at: None,
            buf: vec![0; PW * PH * 4],
            px: vec![0; PW * PH],
        }
    }

    pub fn present(&self) -> bool {
        self.path.is_some()
    }

    fn start(&mut self, from: usize) {
        let Some(path) = &self.path else { return };
        if let Some((mut c, _)) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
        let mut child = Command::new("ffmpeg")
            .args(["-v", "error", "-ss", &format!("{:.4}", from as f32 / 60.0)])
            .args(["-i", path])
            .args(["-f", "rawvideo", "-pix_fmt", "bgra"])
            .args(["-s", &format!("{PW}x{PH}"), "-r", "60", "-"])
            .stdout(Stdio::piped())
            .stdin(Stdio::null())
            .spawn()
            .expect("ffmpeg must be on PATH to read the footage");
        let out = child.stdout.take().expect("ffmpeg stdout");
        self.child = Some((child, out));
        self.at = from.checked_sub(1);
    }

    /// Frame `idx` (60 fps) into the cache. Sequential reads stream; a jump
    /// backwards or far ahead restarts the decoder there.
    fn seek(&mut self, idx: usize) {
        if self.at == Some(idx) {
            return;
        }
        let ahead = self.at.map(|a| idx > a && idx - a < 90).unwrap_or(false);
        if self.child.is_none() || !ahead {
            self.start(idx);
        }
        while self.at.is_none_or(|a| a < idx) {
            let Some((_, out)) = &mut self.child else {
                return;
            };
            if out.read_exact(&mut self.buf).is_err() {
                // Past the end: keep the last frame.
                self.at = Some(idx);
                return;
            }
            self.at = Some(self.at.map_or(0, |a| a + 1));
        }
        for (p, c) in self.px.iter_mut().zip(self.buf.as_chunks::<4>().0) {
            *p = (c[2] as u32) << 16 | (c[1] as u32) << 8 | c[0] as u32;
        }
    }

    /// Paste the reel's frame for film time `t` into the panel, rows
    /// `rows` of it only (the panel opens and closes as a band), with
    /// each row shifted by `shift(row)` pixels for the cut glitch.
    pub fn draw(&mut self, f: &mut Frame, t: f32, rows: (i32, i32), shift: impl Fn(i32) -> i32) {
        let (x0, y0) = (PANEL.0, PANEL.1);
        if !self.present() {
            for y in rows.0.max(0)..rows.1.min(PH as i32) {
                for x in 0..PW as i32 {
                    let grid = x % 48 == 0 || y % 48 == 0;
                    f.px[(y0 + y) as usize * W + (x0 + x) as usize] =
                        if grid { 0x0b2a1f } else { 0x04100b };
                }
            }
            return;
        }
        self.seek(((t - REEL_FROM).max(0.0) * 60.0).round() as usize);
        for y in rows.0.max(0)..rows.1.min(PH as i32) {
            let s = shift(y);
            let dst = (y0 + y) as usize * W;
            for x in 0..PW as i32 {
                let sx = (x - s).clamp(0, PW as i32 - 1) as usize;
                f.px[dst + (x0 + x) as usize] = self.px[y as usize * PW + sx];
            }
        }
    }
}

impl Drop for Footage {
    fn drop(&mut self) {
        if let Some((mut c, _)) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}
