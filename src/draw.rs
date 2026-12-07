//! Xbox-style toast and the achievements list, drawn into a 32-bit DIB: shapes in Rust
//! (antialiased), text with GDI, then the alpha mask is applied (premultiplied for UpdateLayeredWindow).
use crate::data::LIST;
use crate::icons::Icon;
use crate::state::Progress;
use crate::win::*;
use std::ffi::c_void;

pub struct Canvas {
    pub dc: HANDLE,
    bmp: HANDLE,
    old: HANDLE,
    bits: *mut u32,
    pub w: i32,
    pub h: i32,
    mask: Vec<u8>,
}

pub type Rgb = (u8, u8, u8);
const GREEN: Rgb = (0x10, 0x7c, 0x10);
const GREEN_LIGHT: Rgb = (0x3a, 0xb0, 0x3a);
const PANEL: Rgb = (0x1b, 0x1b, 0x1d);
const CARD: Rgb = (0x2a, 0x2a, 0x2e);
const WHITE: Rgb = (0xff, 0xff, 0xff);
const GREY: Rgb = (0xa8, 0xa8, 0xb0);
const DARK_GREY: Rgb = (0x55, 0x55, 0x5c);

impl Canvas {
    pub fn new(w: i32, h: i32) -> Canvas {
        unsafe {
            let bi = BITMAPINFOHEADER { size: 40, width: w, height: -h, planes: 1, bit_count: 32, compression: 0,
                size_image: 0, xppm: 0, yppm: 0, clr_used: 0, clr_important: 0 };
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bits: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &bi, 0, &mut bits, std::ptr::null_mut(), 0);
            let old = SelectObject(dc, bmp);
            SetBkMode(dc, 1); // TRANSPARENT
            std::ptr::write_bytes(bits as *mut u32, 0, (w * h) as usize);
            Canvas { dc, bmp, old, bits: bits as *mut u32, w, h, mask: vec![0; (w * h) as usize] }
        }
    }

    fn px(&mut self) -> &mut [u32] {
        unsafe { std::slice::from_raw_parts_mut(self.bits, (self.w * self.h) as usize) }
    }

    /// Paints with coverage `cov(x, y)` in 0..=1 (centre of pixel), colour `c`, opacity `a`.
    fn paint(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Rgb, a: u8, cov: impl Fn(f32, f32) -> f32) {
        let (w, h) = (self.w, self.h);
        let xs = (x0.floor() as i32).max(0);
        let xe = (x1.ceil() as i32).min(w);
        let ys = (y0.floor() as i32).max(0);
        let ye = (y1.ceil() as i32).min(h);
        for y in ys..ye {
            for x in xs..xe {
                let k = cov(x as f32 + 0.5, y as f32 + 0.5).clamp(0.0, 1.0);
                if k <= 0.0 {
                    continue;
                }
                let i = (y * w + x) as usize;
                let p = self.px()[i];
                let mix = |old: u32, new: u8| (old as f32 + (new as f32 - old as f32) * k) as u32;
                let r = mix((p >> 16) & 255, c.0);
                let g = mix((p >> 8) & 255, c.1);
                let b = mix(p & 255, c.2);
                self.px()[i] = (r << 16) | (g << 8) | b;
                let m = &mut self.mask[i];
                *m = (*m as f32 + (a as f32 - *m as f32).max(0.0) * k) as u8;
            }
        }
    }

    pub fn rrect(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Rgb, a: u8) {
        let r = r.min(w / 2.0).min(h / 2.0);
        self.paint(x, y, x + w, y + h, c, a, |px, py| {
            let qx = (px - (x + w / 2.0)).abs() - (w / 2.0 - r);
            let qy = (py - (y + h / 2.0)).abs() - (h / 2.0 - r);
            let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
            0.5 - d
        });
    }

    pub fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Rgb, a: u8) {
        self.paint(cx - r - 1.0, cy - r - 1.0, cx + r + 1.0, cy + r + 1.0, c, a, |px, py| {
            r + 0.5 - ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
        });
    }

    /// A trophy: cup with handles, stem and base, inside a circle of radius `r`.
    pub fn trophy(&mut self, cx: f32, cy: f32, r: f32, fg: Rgb, bg: Rgb) {
        for side in [-1.0, 1.0] {
            self.circle(cx + side * 0.36 * r, cy - 0.22 * r, 0.2 * r, fg, 255);
            self.circle(cx + side * 0.36 * r, cy - 0.22 * r, 0.1 * r, bg, 255);
        }
        self.rrect(cx - 0.36 * r, cy - 0.5 * r, 0.72 * r, 0.62 * r, 0.3 * r, fg, 255);
        self.rrect(cx - 0.36 * r, cy - 0.5 * r, 0.72 * r, 0.2 * r, 0.0, fg, 255);
        self.rrect(cx - 0.07 * r, cy + 0.05 * r, 0.14 * r, 0.3 * r, 0.0, fg, 255);
        self.rrect(cx - 0.3 * r, cy + 0.32 * r, 0.6 * r, 0.14 * r, 0.04 * r, fg, 255);
    }

    /// A check mark drawn as two thick strokes.
    pub fn check(&mut self, cx: f32, cy: f32, r: f32, c: Rgb) {
        let t = 0.13 * r;
        let seg = |s: &mut Canvas, ax: f32, ay: f32, bx: f32, by: f32| {
            s.paint(ax.min(bx) - t, ay.min(by) - t, ax.max(bx) + t, ay.max(by) + t, c, 255, |px, py| {
                let (dx, dy) = (bx - ax, by - ay);
                let k = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                t + 0.5 - ((px - ax - k * dx).powi(2) + (py - ay - k * dy).powi(2)).sqrt()
            });
        };
        seg(self, cx - 0.45 * r, cy + 0.0 * r, cx - 0.12 * r, cy + 0.33 * r);
        seg(self, cx - 0.12 * r, cy + 0.33 * r, cx + 0.48 * r, cy - 0.3 * r);
    }

    /// An icon scaled into a `size` square with rounded corners (area-averaged); `dim` greys and darkens it.
    pub fn image(&mut self, icon: &Icon, x: f32, y: f32, size: f32, r: f32, dim: bool) {
        let n = size.round().max(1.0) as usize;
        let (x0, y0) = (x.round() as i32, y.round() as i32);
        for ty in 0..n {
            for tx in 0..n {
                // source box of this target pixel
                let sx0 = tx * icon.w / n;
                let sx1 = ((tx + 1) * icon.w / n).max(sx0 + 1);
                let sy0 = ty * icon.h / n;
                let sy1 = ((ty + 1) * icon.h / n).max(sy0 + 1);
                let mut acc = [0f32; 4];
                for sy in sy0..sy1 {
                    for sx in sx0..sx1 {
                        let p = icon.px[sy * icon.w + sx];
                        let a = p[3] as f32;
                        for c in 0..3 {
                            acc[c] += p[c] as f32 * a;
                        }
                        acc[3] += a;
                    }
                }
                if acc[3] <= 0.0 {
                    continue;
                }
                let cnt = ((sx1 - sx0) * (sy1 - sy0)) as f32;
                let (mut b, mut g, mut rr) = (acc[0] / acc[3], acc[1] / acc[3], acc[2] / acc[3]);
                if dim {
                    let l = 0.3 * rr + 0.59 * g + 0.11 * b;
                    b = l * 0.38;
                    g = l * 0.38;
                    rr = l * 0.38;
                }
                let alpha = acc[3] / cnt / 255.0;
                // rounded-square coverage
                let (cx, cy) = (tx as f32 + 0.5 - n as f32 / 2.0, ty as f32 + 0.5 - n as f32 / 2.0);
                let half = n as f32 / 2.0 - r;
                let (qx, qy) = (cx.abs() - half, cy.abs() - half);
                let d = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - r;
                let k = (0.5 - d).clamp(0.0, 1.0) * alpha;
                let (px, py) = (x0 + tx as i32, y0 + ty as i32);
                if k > 0.0 && px >= 0 && py >= 0 && px < self.w && py < self.h {
                    let col = (rr as u8, g as u8, b as u8);
                    let fx = px as f32;
                    let fy = py as f32;
                    self.paint(fx, fy, fx + 1.0, fy + 1.0, col, 255, |_, _| k);
                }
            }
        }
    }

    /// Text in a box; `fmt` is a DrawText format (DT_*). Text keeps the mask of what is under it.
    pub fn text(&mut self, s: &str, x: f32, y: f32, w: f32, h: f32, size: f32, bold: bool, c: Rgb, fmt: u32) {
        unsafe {
            let face = wide("Segoe UI");
            let f = CreateFontW(-(size.round() as i32), 0, 0, 0, if bold { 600 } else { 400 }, 0, 0, 0, 1, 0, 0, 5, 0, face.as_ptr());
            let old = SelectObject(self.dc, f);
            SetTextColor(self.dc, (c.2 as u32) << 16 | (c.1 as u32) << 8 | c.0 as u32);
            let mut r = RECT { left: x as i32, top: y as i32, right: (x + w) as i32, bottom: (y + h) as i32 };
            let t: Vec<u16> = s.encode_utf16().collect();
            DrawTextW(self.dc, t.as_ptr(), t.len() as i32, &mut r, fmt | DT_NOPREFIX);
            SelectObject(self.dc, old);
            DeleteObject(f);
        }
    }

    /// Premultiplies colours by the mask; call once, after all drawing.
    pub fn finish(&mut self) {
        unsafe { GdiFlush() };
        for i in 0..(self.w * self.h) as usize {
            let a = self.mask[i] as u32;
            let p = self.px()[i];
            let pm = |c: u32| (c * a + 127) / 255;
            self.px()[i] = a << 24 | pm((p >> 16) & 255) << 16 | pm((p >> 8) & 255) << 8 | pm(p & 255);
        }
    }

    /// Straight-alpha BGRA rows over a dark checker, for looking at a render outside the game.
    pub fn to_bmp(&mut self) -> Vec<u8> {
        let (w, h) = (self.w as usize, self.h as usize);
        let mut out = Vec::with_capacity(54 + w * h * 4);
        let size = (54 + w * h * 4) as u32;
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&[0, 0, 0, 0, 54, 0, 0, 0, 40, 0, 0, 0]);
        out.extend_from_slice(&(w as i32).to_le_bytes());
        out.extend_from_slice(&(-(h as i32)).to_le_bytes());
        out.extend_from_slice(&[1, 0, 32, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&[0; 20]);
        for y in 0..h {
            for x in 0..w {
                let p = self.px()[y * w + x];
                let a = (p >> 24) as f32 / 255.0;
                let bg = if (x / 16 + y / 16) % 2 == 0 { 90.0 } else { 140.0 };
                for sh in [0, 8, 16] {
                    out.push((((p >> sh) & 255) as f32 + bg * (1.0 - a)) as u8);
                }
                out.push(255);
            }
        }
        out
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}

pub const DT_CENTER: u32 = 0x1;
pub const DT_RIGHT: u32 = 0x2;
pub const DT_VCENTER: u32 = 0x4;
pub const DT_SINGLELINE: u32 = 0x20;
pub const DT_NOPREFIX: u32 = 0x800;
pub const DT_END_ELLIPSIS: u32 = 0x8000;
const LINE: u32 = DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS;

/// The unlock toast, about 560x96 at scale 1: green circle with a trophy, two lines of text.
pub fn toast(id: usize, icon: Option<&Icon>, s: f32) -> Canvas {
    let (name, score, _) = LIST[id];
    let (w, h) = ((560.0 * s) as i32, (96.0 * s) as i32);
    let mut c = Canvas::new(w, h);
    let (wf, hf) = (w as f32, h as f32);
    c.rrect(0.0, 0.0, wf, hf, hf / 2.0, PANEL, 240);
    let r = hf / 2.0 - 10.0 * s;
    match icon {
        Some(i) => c.image(i, hf / 2.0 - r, hf / 2.0 - r, r * 2.0, r * 0.5, false),
        None => {
            c.circle(hf / 2.0, hf / 2.0, r, GREEN, 255);
            c.trophy(hf / 2.0, hf / 2.0, r, WHITE, GREEN);
        }
    }
    let tx = hf + 6.0 * s;
    let tw = wf - tx - hf / 2.0;
    c.text("Достижение разблокировано", tx, 16.0 * s, tw, 30.0 * s, 19.0 * s, false, GREY, LINE);
    c.text(&format!("{score} G  –  {name}"), tx, 46.0 * s, tw, 34.0 * s, 23.0 * s, true, WHITE, LINE);
    c.finish();
    c
}

pub const PER_COLUMN: usize = 9;
pub const PER_PAGE: usize = PER_COLUMN * 2;

pub fn pages() -> usize {
    LIST.len().div_ceil(PER_PAGE)
}

/// The list: header with totals, two columns of cards, footer with keys and page.
pub fn list(p: &Progress, icons: &[Option<Icon>], page: usize, s: f32) -> Canvas {
    let (cw, ch, gap, pad) = (520.0 * s, 64.0 * s, 10.0 * s, 24.0 * s);
    let head = 84.0 * s;
    let foot = 44.0 * s;
    let w = (pad * 2.0 + cw * 2.0 + gap) as i32;
    let h = (head + (ch + gap) * PER_COLUMN as f32 - gap + foot + pad) as i32;
    let mut c = Canvas::new(w, h);
    c.rrect(0.0, 0.0, w as f32, h as f32, 18.0 * s, PANEL, 238);

    let (n, score) = p.unlocked();
    c.circle(pad + 22.0 * s, 42.0 * s, 22.0 * s, GREEN, 255);
    c.trophy(pad + 22.0 * s, 42.0 * s, 22.0 * s, WHITE, GREEN);
    c.text("Достижения", pad + 56.0 * s, 18.0 * s, 400.0 * s, 48.0 * s, 30.0 * s, true, WHITE, LINE);
    let totals = format!("{n} из {}   ·   {score} / {} G", LIST.len(), crate::data::total_score());
    c.text(&totals, w as f32 - pad - 500.0 * s, 18.0 * s, 500.0 * s, 48.0 * s, 22.0 * s, false, GREY, LINE | DT_RIGHT);
    // overall bar
    let bw = w as f32 - pad * 2.0;
    c.rrect(pad, 72.0 * s, bw, 4.0 * s, 2.0 * s, DARK_GREY, 255);
    if score > 0 {
        c.rrect(pad, 72.0 * s, bw * score as f32 / crate::data::total_score() as f32, 4.0 * s, 2.0 * s, GREEN_LIGHT, 255);
    }

    for slot in 0..PER_PAGE {
        let i = page * PER_PAGE + slot;
        if i >= LIST.len() {
            break;
        }
        let (name, pts, how) = LIST[i];
        let e = p.items[i];
        let done = e.unlocked_at != 0;
        let x = pad + (slot / PER_COLUMN) as f32 * (cw + gap);
        let y = head + (slot % PER_COLUMN) as f32 * (ch + gap);
        c.rrect(x, y, cw, ch, 10.0 * s, CARD, 255);
        let (icx, icy, ir) = (x + 32.0 * s, y + ch / 2.0, 20.0 * s);
        let label = if e.pct > 0 { format!("{}%", e.pct) } else { "—".into() };
        if let Some(Some(icon)) = icons.get(i) {
            let sz = 46.0 * s;
            c.image(icon, icx - sz / 2.0, icy - sz / 2.0, sz, 8.0 * s, !done);
            if done {
                let (bx, by, br) = (icx + sz / 2.0 - 4.0 * s, icy + sz / 2.0 - 4.0 * s, 9.0 * s);
                c.circle(bx, by, br + 2.0 * s, CARD, 255);
                c.circle(bx, by, br, GREEN, 255);
                c.check(bx, by, br, WHITE);
            } else {
                c.text(&label, icx - ir, icy - ir, ir * 2.0, ir * 2.0, 13.0 * s, true, WHITE, LINE | DT_CENTER);
            }
        } else if done {
            c.circle(icx, icy, ir, GREEN, 255);
            c.check(icx, icy, ir, WHITE);
        } else {
            c.circle(icx, icy, ir, DARK_GREY, 255);
            c.circle(icx, icy, ir - 2.5 * s, CARD, 255);
            c.text(&label, icx - ir, icy - ir, ir * 2.0, ir * 2.0, 12.5 * s, true, GREY, LINE | DT_CENTER);
        }
        let tx = x + 64.0 * s;
        let tw = cw - 64.0 * s - 70.0 * s;
        c.text(name, tx, y + 8.0 * s, tw, 24.0 * s, 17.5 * s, true, if done { WHITE } else { (0xdd, 0xdd, 0xe2) }, LINE);
        c.text(how, tx, y + 31.0 * s, cw - 64.0 * s - 14.0 * s, 20.0 * s, 13.5 * s, false, GREY, LINE);
        c.text(&format!("{pts} G"), x + cw - 74.0 * s, y + 8.0 * s, 60.0 * s, 24.0 * s, 16.0 * s, true,
            if done { GREEN_LIGHT } else { GREY }, LINE | DT_RIGHT);
        if !done && e.pct > 0 {
            let (bx, by, bwid) = (tx, y + ch - 9.0 * s, cw - 64.0 * s - 14.0 * s);
            c.rrect(bx, by, bwid, 4.0 * s, 2.0 * s, DARK_GREY, 255);
            c.rrect(bx, by, (bwid * e.pct as f32 / 100.0).max(4.0 * s), 4.0 * s, 2.0 * s, GREEN_LIGHT, 255);
        }
    }

    let fy = h as f32 - pad - foot + 14.0 * s;
    c.text("F7 или LB+RB+↓ — закрыть      PgUp / PgDn или ← → на крестовине — листать", pad, fy, bw - 160.0 * s, foot, 14.5 * s, false, GREY, LINE);
    c.text(&format!("Стр. {} / {}", page + 1, pages()), w as f32 - pad - 160.0 * s, fy, 160.0 * s, foot, 14.5 * s, true, GREY, LINE | DT_RIGHT);
    c.finish();
    c
}
