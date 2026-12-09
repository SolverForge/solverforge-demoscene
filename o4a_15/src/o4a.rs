// The Optimization4All mark, beside the community's name on the end card:
// the organiser's own symbol from optimization4all.com (its favicon, cropped
// to the mark and scaled once with ffmpeg into assets/o4a-mark.pam, RGBA).
// Used only to name the event the talk is part of. The PAM header is parsed
// by hand; the pixels are blended over the frame in their own colours.
use crate::gfx::Frame;

const PAM: &[u8] = include_bytes!("../assets/o4a-mark.pam");

pub struct Mark {
    pub w: usize,
    pub h: usize,
    rgba: &'static [u8],
}

impl Mark {
    pub fn load() -> Self {
        let end = PAM
            .windows(7)
            .position(|w| w == b"ENDHDR\n")
            .expect("PAM header");
        let header = std::str::from_utf8(&PAM[..end]).expect("PAM header is text");
        let field = |name: &str| -> usize {
            header
                .lines()
                .find_map(|l| l.strip_prefix(name))
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or_else(|| panic!("PAM {name}"))
        };
        let (w, h) = (field("WIDTH"), field("HEIGHT"));
        assert_eq!(field("DEPTH"), 4, "the mark is RGBA");
        let rgba = &PAM[end + 7..];
        assert_eq!(rgba.len(), w * h * 4);
        Self { w, h, rgba }
    }

    /// Draw with its top-left at (x, y), opacity `a`.
    pub fn draw(&self, f: &mut Frame, x: i32, y: i32, a: f32) {
        if a <= 0.0 {
            return;
        }
        for (i, p) in self.rgba.as_chunks::<4>().0.iter().enumerate() {
            let k = p[3] as f32 / 255.0 * a;
            if k > 0.0 {
                let rgb = (p[0] as u32) << 16 | (p[1] as u32) << 8 | p[2] as u32;
                f.blend(x + (i % self.w) as i32, y + (i / self.w) as i32, rgb, k);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_mark_decodes() {
        let m = super::Mark::load();
        assert_eq!((m.w, m.h), (112, 55));
    }
}
