//! A small software canvas: antialiased shapes, gradients, soft shadows, images and text,
//! composited with straight "over". The result goes to a layered window as premultiplied BGRA.
#![allow(clippy::too_many_arguments)]
use crate::text;

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rgba(pub f32, pub f32, pub f32, pub f32);

impl Rgba {
    pub const fn hex(v: u32) -> Rgba {
        Rgba(((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0)
    }
    pub const fn a(self, a: f32) -> Rgba {
        Rgba(self.0, self.1, self.2, a)
    }
    pub fn mix(self, o: Rgba, t: f32) -> Rgba {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Rgba(l(self.0, o.0), l(self.1, o.1), l(self.2, o.2), l(self.3, o.3))
    }
}

#[derive(Clone, Copy)]
pub enum Paint {
    Solid(Rgba),
    /// From `0` at (x0, y0) to `1` at (x1, y1).
    Linear(Rgba, Rgba, f32, f32, f32, f32),
}

impl Paint {
    fn at(&self, x: f32, y: f32) -> Rgba {
        match *self {
            Paint::Solid(c) => c,
            Paint::Linear(a, b, x0, y0, x1, y1) => {
                let (dx, dy) = (x1 - x0, y1 - y0);
                let t = (((x - x0) * dx + (y - y0) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
                a.mix(b, t)
            }
        }
    }
}

impl From<Rgba> for Paint {
    fn from(c: Rgba) -> Paint {
        Paint::Solid(c)
    }
}

pub struct Image {
    pub w: usize,
    pub h: usize,
    /// straight RGBA, 0 to 255
    pub px: Vec<[u8; 4]>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Align {
    Left,
    Center,
    Right,
}

pub struct Canvas {
    pub w: usize,
    pub h: usize,
    /// premultiplied RGBA, 0 to 1
    px: Vec<[f32; 4]>,
}

/// Signed distance from (px, py) to a rounded rectangle; negative inside.
fn rrect_sd(px: f32, py: f32, x: f32, y: f32, w: f32, h: f32, r: f32) -> f32 {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    let qx = (px - (x + w / 2.0)).abs() - (w / 2.0 - r);
    let qy = (py - (y + h / 2.0)).abs() - (h / 2.0 - r);
    (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r
}

impl Canvas {
    pub fn new(w: usize, h: usize) -> Canvas {
        Canvas { w, h, px: vec![[0.0; 4]; w * h] }
    }

    fn over(&mut self, x: usize, y: usize, c: Rgba, k: f32) {
        let a = (c.3 * k).clamp(0.0, 1.0);
        if a <= 0.0 {
            return;
        }
        let p = &mut self.px[y * self.w + x];
        p[0] = c.0 * a + p[0] * (1.0 - a);
        p[1] = c.1 * a + p[1] * (1.0 - a);
        p[2] = c.2 * a + p[2] * (1.0 - a);
        p[3] = a + p[3] * (1.0 - a);
    }

    /// Paints `paint` with coverage `cov(x, y)` (pixel centres) over the box (x0, y0)-(x1, y1).
    pub fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, paint: Paint, cov: impl Fn(f32, f32) -> f32) {
        let xs = x0.floor().max(0.0) as usize;
        let ys = y0.floor().max(0.0) as usize;
        let xe = (x1.ceil().max(0.0) as usize).min(self.w);
        let ye = (y1.ceil().max(0.0) as usize).min(self.h);
        for y in ys..ye {
            for x in xs..xe {
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let k = cov(fx, fy).clamp(0.0, 1.0);
                if k > 0.0 {
                    self.over(x, y, paint.at(fx, fy), k);
                }
            }
        }
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, paint: impl Into<Paint>) {
        self.fill(x - 1.0, y - 1.0, x + w + 1.0, y + h + 1.0, paint.into(), |px, py| 0.5 - rrect_sd(px, py, x, y, w, h, r));
    }

    /// A border of width `t` inside the rounded rectangle.
    pub fn rrect_line(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, t: f32, paint: impl Into<Paint>) {
        self.fill(x - 1.0, y - 1.0, x + w + 1.0, y + h + 1.0, paint.into(), |px, py| {
            let d = rrect_sd(px, py, x, y, w, h, r);
            (0.5 - d).min(0.5 + d + t)
        });
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, paint: impl Into<Paint>) {
        self.fill(cx - r - 1.0, cy - r - 1.0, cx + r + 1.0, cy + r + 1.0, paint.into(), |px, py| {
            r + 0.5 - ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
        });
    }

    /// A ring of thickness `t`, from 12 o'clock clockwise over `frac` of the circle.
    pub fn arc(&mut self, cx: f32, cy: f32, r: f32, t: f32, frac: f32, paint: impl Into<Paint>) {
        let frac = frac.clamp(0.0, 1.0);
        if frac <= 0.0 {
            return;
        }
        let end = frac * std::f32::consts::TAU;
        let rm = r - t / 2.0;
        let cap = |a: f32| (cx + rm * a.sin(), cy - rm * a.cos());
        let (sx, sy) = cap(0.0);
        let (ex, ey) = cap(end);
        self.fill(cx - r - 1.0, cy - r - 1.0, cx + r + 1.0, cy + r + 1.0, paint.into(), |px, py| {
            let (dx, dy) = (px - cx, py - cy);
            let d = (dx * dx + dy * dy).sqrt();
            let band = (0.5 - (d - rm).abs() + t / 2.0).clamp(0.0, 1.0);
            let mut ang = dx.atan2(-dy);
            if ang < 0.0 {
                ang += std::f32::consts::TAU;
            }
            let inside = if frac >= 1.0 || ang <= end { band } else { 0.0 };
            // round caps
            let capk = |qx: f32, qy: f32| t / 2.0 + 0.5 - ((px - qx).powi(2) + (py - qy).powi(2)).sqrt();
            inside.max(capk(sx, sy)).max(capk(ex, ey))
        });
    }

    /// A thick line segment with round ends.
    pub fn line(&mut self, ax: f32, ay: f32, bx: f32, by: f32, t: f32, paint: impl Into<Paint>) {
        let h = t / 2.0;
        self.fill(ax.min(bx) - h - 1.0, ay.min(by) - h - 1.0, ax.max(bx) + h + 1.0, ay.max(by) + h + 1.0, paint.into(), |px, py| {
            let (dx, dy) = (bx - ax, by - ay);
            let k = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
            h + 0.5 - ((px - ax - k * dx).powi(2) + (py - ay - k * dy).powi(2)).sqrt()
        });
    }

    /// A soft shadow of a rounded rectangle: its shape, blurred by `blur` pixels.
    pub fn shadow(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, blur: f32, c: Rgba) {
        let pad = (blur * 2.0).ceil();
        let (bx, by) = ((x - pad).floor(), (y - pad).floor());
        let (bw, bh) = ((w + pad * 2.0).ceil() as usize + 2, (h + pad * 2.0).ceil() as usize + 2);
        let mut m: Vec<f32> = (0..bw * bh)
            .map(|i| {
                let (px, py) = (bx + (i % bw) as f32 + 0.5, by + (i / bw) as f32 + 0.5);
                (0.5 - rrect_sd(px, py, x, y, w, h, r)).clamp(0.0, 1.0)
            })
            .collect();
        // three box blurs make a near-Gaussian one
        let rad = ((blur / 2.0).round() as usize).max(1);
        for _ in 0..3 {
            m = box_blur(&m, bw, bh, rad, true);
            m = box_blur(&m, bw, bh, rad, false);
        }
        for j in 0..bh {
            for i in 0..bw {
                let (cx, cy) = (bx as i64 + i as i64, by as i64 + j as i64);
                if cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h {
                    self.over(cx as usize, cy as usize, c, m[j * bw + i]);
                }
            }
        }
    }

    /// Keeps only what lies inside the rounded rectangle (x, y, w, h): for shapes that unfold.
    pub fn clip_rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32) {
        for py in 0..self.h {
            for px in 0..self.w {
                let k = (0.5 - rrect_sd(px as f32 + 0.5, py as f32 + 0.5, x, y, w, h, r)).clamp(0.0, 1.0);
                if k < 1.0 {
                    self.px[py * self.w + px].iter_mut().for_each(|v| *v *= k);
                }
            }
        }
    }

    /// `img` scaled into a `size` square with corner radius `r` (area-averaged). `dim` turns
    /// it grey and dark, for what is still locked.
    pub fn image(&mut self, img: &Image, x: f32, y: f32, size: f32, r: f32, dim: bool) {
        let n = size.round().max(1.0) as usize;
        let (x0, y0) = (x.round(), y.round());
        // cover: crop the longer side
        let side = img.w.min(img.h);
        let (ox, oy) = ((img.w - side) / 2, (img.h - side) / 2);
        for ty in 0..n {
            for tx in 0..n {
                let sx0 = ox + tx * side / n;
                let sx1 = (ox + (tx + 1) * side / n).max(sx0 + 1);
                let sy0 = oy + ty * side / n;
                let sy1 = (oy + (ty + 1) * side / n).max(sy0 + 1);
                let mut acc = [0f32; 4];
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        let p = img.px[sy * img.w + sx];
                        let a = p[3] as f32 / 255.0;
                        for c in 0..3 {
                            acc[c] += p[c] as f32 / 255.0 * a;
                        }
                        acc[3] += a;
                    }
                }
                if acc[3] <= 0.0 {
                    continue;
                }
                let cnt = ((sx1 - sx0) * (sy1 - sy0)) as f32;
                let mut col = Rgba(acc[0] / acc[3], acc[1] / acc[3], acc[2] / acc[3], acc[3] / cnt);
                if dim {
                    let l = (0.3 * col.0 + 0.59 * col.1 + 0.11 * col.2) * 0.42;
                    col = Rgba(l, l, l * 1.05, col.3);
                }
                let (px, py) = (x0 + tx as f32 + 0.5, y0 + ty as f32 + 0.5);
                let k = (0.5 - rrect_sd(px, py, x0, y0, n as f32, n as f32, r)).clamp(0.0, 1.0);
                if k > 0.0 && px >= 0.0 && py >= 0.0 && (px as usize) < self.w && (py as usize) < self.h {
                    self.over(px as usize, py as usize, col, k);
                }
            }
        }
    }

    /// One line of text in the box (x, y, w, h), vertically centred, cut with an ellipsis.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&mut self, s: &str, x: f32, y: f32, w: f32, h: f32, px: f32, weight: u16, c: Rgba, align: Align) -> f32 {
        if s.is_empty() || w <= 0.0 {
            return 0.0;
        }
        let s = text::fit(s, px, weight, w);
        let m = text::render(&s, px, weight);
        let tw = m.w as f32;
        let lx = match align {
            Align::Left => x,
            Align::Center => x + (w - tw) / 2.0,
            Align::Right => x + w - tw,
        };
        let ly = y + (h - m.h as f32) / 2.0;
        let (lx, ly) = (lx.round() as i64 - 1, ly.round() as i64);
        for j in 0..m.h {
            for i in 0..m.w {
                let a = m.a[j * m.w + i];
                let (cx, cy) = (lx + i as i64, ly + j as i64);
                if a > 0 && cx >= 0 && cy >= 0 && (cx as usize) < self.w && (cy as usize) < self.h {
                    self.over(cx as usize, cy as usize, c, a as f32 / 255.0);
                }
            }
        }
        tw
    }

    /// Premultiplied BGRA, as `UpdateLayeredWindow` takes it.
    pub fn bgra(&self) -> Vec<u32> {
        self.px
            .iter()
            .map(|p| {
                let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u32;
                q(p[3]) << 24 | q(p[0]) << 16 | q(p[1]) << 8 | q(p[2])
            })
            .collect()
    }

    /// Straight RGBA bytes, for saving a preview.
    pub fn rgba(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.w * self.h * 4);
        for p in &self.px {
            let a = p[3];
            let un = |v: f32| if a > 0.0 { (v / a).clamp(0.0, 1.0) } else { 0.0 };
            out.extend_from_slice(&[(un(p[0]) * 255.0) as u8, (un(p[1]) * 255.0) as u8, (un(p[2]) * 255.0) as u8, (a * 255.0) as u8]);
        }
        out
    }

    pub fn alpha_at(&self, x: usize, y: usize) -> f32 {
        self.px[y * self.w + x][3]
    }
}

fn box_blur(src: &[f32], w: usize, h: usize, r: usize, horizontal: bool) -> Vec<f32> {
    let mut out = vec![0.0; src.len()];
    let (outer, inner) = if horizontal { (h, w) } else { (w, h) };
    let idx = |o: usize, i: usize| if horizontal { o * w + i } else { i * w + o };
    let win = (2 * r + 1) as f32;
    for o in 0..outer {
        let mut sum = 0.0;
        for i in 0..=r.min(inner - 1) {
            sum += src[idx(o, i)];
        }
        for i in 0..inner {
            out[idx(o, i)] = sum / win;
            if i + r + 1 < inner {
                sum += src[idx(o, i + r + 1)];
            }
            if i >= r {
                sum -= src[idx(o, i - r)];
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shapes_cover_what_they_should() {
        let mut c = Canvas::new(40, 40);
        c.rrect(10.0, 10.0, 20.0, 20.0, 4.0, Rgba::hex(0xffffff));
        assert_eq!(c.alpha_at(20, 20), 1.0);
        assert_eq!(c.alpha_at(2, 2), 0.0);
        assert!(c.alpha_at(10, 10) < 0.6, "corners are rounded");
        let mut s = Canvas::new(60, 60);
        s.shadow(20.0, 20.0, 20.0, 20.0, 4.0, 8.0, Rgba(0.0, 0.0, 0.0, 1.0));
        assert!(s.alpha_at(30, 30) > 0.8 && s.alpha_at(16, 30) > 0.05 && s.alpha_at(1, 1) < 0.01);
    }

    #[test]
    fn premultiplied_output() {
        let mut c = Canvas::new(2, 1);
        c.rrect(-5.0, -5.0, 20.0, 20.0, 0.0, Rgba::hex(0xff0000).a(0.5));
        let p = c.bgra()[0];
        assert_eq!(p >> 24, 128);
        assert_eq!((p >> 16) & 255, 128);
        assert_eq!(&c.rgba()[..4], &[255, 0, 0, 127]);
    }

    #[test]
    fn arc_covers_its_fraction() {
        let mut c = Canvas::new(41, 41);
        c.arc(20.5, 20.5, 20.0, 4.0, 0.25, Rgba::hex(0xffffff));
        assert!(c.alpha_at(38, 20) > 0.9, "3 o'clock is inside a quarter");
        assert!(c.alpha_at(2, 20) < 0.1, "9 o'clock is not");
    }
}
