//! What the player sees: the unlock toast and the achievements list, drawn onto a canvas.
//! Everything here is plain drawing, so it renders the same in the game and in previews.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::input::{self, Device};
use crate::pack::Pack;
use crate::progress::Progress;

// The mod's own look: night violet panels, gold for what is earned.
const PANEL_TOP: Rgba = Rgba::hex(0x1d1b26);
const PANEL_BOTTOM: Rgba = Rgba::hex(0x121118);
const CARD_TOP: Rgba = Rgba::hex(0x26232f);
const CARD_BOTTOM: Rgba = Rgba::hex(0x1e1c26);
const CARD_DONE_TOP: Rgba = Rgba::hex(0x2e2a26);
const LINE: Rgba = Rgba(1.0, 1.0, 1.0, 0.07);
const GOLD: Rgba = Rgba::hex(0xf4c25b);
const GOLD_DEEP: Rgba = Rgba::hex(0xd9822b);
const VIOLET: Rgba = Rgba::hex(0x8b5cf6);
const WHITE: Rgba = Rgba::hex(0xf5f3fa);
const GREY: Rgba = Rgba::hex(0xa6a2b5);
const DIM: Rgba = Rgba::hex(0x6d697c);
const TRACK: Rgba = Rgba::hex(0x3a3746);
const SHADOW: Rgba = Rgba(0.0, 0.0, 0.0, 0.55);

fn gold(x0: f32, y0: f32, x1: f32, y1: f32) -> Paint {
    Paint::Linear(GOLD, GOLD_DEEP, x0, y0, x1, y1)
}

/// The mod's emblem: a gold medal with a star. Also stands in for an achievement without an icon.
pub fn emblem(c: &mut Canvas, cx: f32, cy: f32, r: f32, lit: bool) {
    let (ring, star) = if lit { (gold(cx - r, cy - r, cx + r, cy + r), gold(cx, cy - r, cx, cy + r)) } else { (TRACK.into(), DIM.into()) };
    c.circle(cx, cy, r, ring);
    c.circle(cx, cy, r * 0.82, Paint::Linear(Rgba::hex(0x2c2838), Rgba::hex(0x17151e), cx, cy - r, cx, cy + r));
    star_shape(c, cx, cy + r * 0.03, r * 0.5, star);
}

fn star_shape(c: &mut Canvas, cx: f32, cy: f32, r: f32, paint: Paint) {
    let pts: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let a = i as f32 * std::f32::consts::PI / 5.0;
            let rr = if i % 2 == 0 { r } else { r * 0.45 };
            (cx + rr * a.sin(), cy - rr * a.cos())
        })
        .collect();
    polygon(c, &pts, paint);
}

/// A filled polygon, 4x4 supersampled.
fn polygon(c: &mut Canvas, pts: &[(f32, f32)], paint: Paint) {
    let inside = |x: f32, y: f32| {
        let mut odd = false;
        let mut j = pts.len() - 1;
        for i in 0..pts.len() {
            let (xi, yi) = pts[i];
            let (xj, yj) = pts[j];
            if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
                odd = !odd;
            }
            j = i;
        }
        odd
    };
    let x0 = pts.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let x1 = pts.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let y0 = pts.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let y1 = pts.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    c.fill(x0, y0, x1, y1, paint, |px, py| {
        let mut n = 0;
        for sy in 0..4 {
            for sx in 0..4 {
                if inside(px - 0.5 + (sx as f32 + 0.5) / 4.0, py - 0.5 + (sy as f32 + 0.5) / 4.0) {
                    n += 1;
                }
            }
        }
        n as f32 / 16.0
    });
}

/// A padlock, for a hidden achievement that is still locked.
fn lock(c: &mut Canvas, cx: f32, cy: f32, s: f32, col: Rgba) {
    c.arc(cx, cy - s * 0.12, s * 0.3, s * 0.09, 1.0, col);
    c.rrect(cx - s * 0.36, cy - s * 0.1, s * 0.72, s * 0.52, s * 0.08, col);
    c.circle(cx, cy + s * 0.12, s * 0.07, Rgba::hex(0x1e1c26));
}

fn check(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba) {
    let t = r * 0.26;
    c.line(cx - r * 0.42, cy + r * 0.02, cx - r * 0.1, cy + r * 0.34, t, col);
    c.line(cx - r * 0.1, cy + r * 0.34, cx + r * 0.45, cy - r * 0.3, t, col);
}

fn upper(s: &str) -> String {
    s.to_uppercase()
}

/// The unlock toast.
pub fn toast(w: &Words, name: &str, icon: Option<&Image>, got: usize, total: usize, s: f32) -> Canvas {
    let pad = 18.0 * s;
    let (bw, bh) = (540.0 * s, 96.0 * s);
    let mut c = Canvas::new((bw + pad * 2.0).ceil() as usize, (bh + pad * 2.0).ceil() as usize);
    let (x, y) = (pad, pad);
    c.shadow(x, y + 4.0 * s, bw, bh, bh / 2.0, 14.0 * s, SHADOW);
    c.rrect(x, y, bw, bh, bh / 2.0, Paint::Linear(PANEL_TOP.a(0.97), PANEL_BOTTOM.a(0.97), x, y, x, y + bh));
    c.rrect_line(x, y, bw, bh, bh / 2.0, 1.2 * s, LINE);
    // icon in a gold ring
    let (icx, icy, ir) = (x + bh / 2.0, y + bh / 2.0, bh / 2.0 - 12.0 * s);
    c.circle(icx, icy, ir + 3.0 * s, gold(icx - ir, icy - ir, icx + ir, icy + ir));
    match icon {
        Some(img) => {
            c.circle(icx, icy, ir, PANEL_BOTTOM);
            c.image(img, icx - ir, icy - ir, ir * 2.0, ir, false);
        }
        None => emblem(&mut c, icx, icy, ir, true),
    }
    let tx = x + bh + 4.0 * s;
    let right = 88.0 * s;
    let tw = bw - (tx - x) - right;
    c.text(&upper(w.unlocked_toast), tx, y + 18.0 * s, tw, 24.0 * s, 14.5 * s, 700, GOLD, Align::Left);
    c.text(name, tx, y + 42.0 * s, tw, 36.0 * s, 23.0 * s, 600, WHITE, Align::Left);
    if total > 0 {
        let cx = x + bw - right / 2.0 - 14.0 * s;
        let cy = y + bh / 2.0;
        let r = 27.0 * s;
        c.arc(cx, cy, r, 4.0 * s, 1.0, TRACK);
        c.arc(cx, cy, r, 4.0 * s, got as f32 / total as f32, gold(cx - r, cy, cx + r, cy));
        c.text(&format!("{got}"), cx - r, cy - 15.0 * s, r * 2.0, 20.0 * s, 15.5 * s, 700, WHITE, Align::Center);
        c.text(&format!("/{total}"), cx - r, cy + 1.0 * s, r * 2.0, 14.0 * s, 11.0 * s, 600, GREY, Align::Center);
    }
    c
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Filter {
    All,
    Unlocked,
    Locked,
}

impl Filter {
    pub fn next(self) -> Filter {
        match self {
            Filter::All => Filter::Unlocked,
            Filter::Unlocked => Filter::Locked,
            Filter::Locked => Filter::All,
        }
    }
}

pub const PER_COLUMN: usize = 8;
pub const PER_PAGE: usize = PER_COLUMN * 2;

/// The ids the list shows under `filter`: unlocked first by unlock time is not what a
/// checklist wants, so the pack's order is kept.
pub fn visible(p: &Progress, pack: &Pack, filter: Filter) -> Vec<u32> {
    pack.all_ids(p.items.keys().copied())
        .into_iter()
        .filter(|id| match filter {
            Filter::All => true,
            Filter::Unlocked => p.get(*id).unlocked(),
            Filter::Locked => !p.get(*id).unlocked(),
        })
        .collect()
}

pub fn pages(count: usize) -> usize {
    count.div_ceil(PER_PAGE).max(1)
}

pub struct ListState {
    pub filter: Filter,
    pub page: usize,
    pub reveal_hidden: bool,
    /// Name of the key that closes the list, for the hint.
    pub key: String,
    /// What was pressed last: the footer shows its buttons.
    pub device: Device,
}

/// The name and description shown for `id`, keeping hidden ones secret while locked.
pub fn label(w: &Words, pack: &Pack, p: &Progress, id: u32, reveal: bool) -> (String, String, bool) {
    let secret = pack.is_hidden(id) && !p.get(id).unlocked() && !reveal;
    if secret {
        return (w.hidden_name.into(), w.hidden_desc.into(), true);
    }
    let name = pack.name(id).map(str::to_string).unwrap_or_else(|| i18n::fill(w.numbered, id, ""));
    (name, pack.description(id).unwrap_or("").to_string(), false)
}

fn keycap(c: &mut Canvas, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = 13.0 * s;
    let tw = crate::text::width(label, px, 700) + 14.0 * s;
    c.rrect(x, y, tw, 24.0 * s, 6.0 * s, TRACK);
    c.rrect_line(x, y, tw, 24.0 * s, 6.0 * s, 1.0 * s, LINE);
    c.text(label, x, y, tw, 24.0 * s, px, 700, WHITE, Align::Center);
    tw
}

/// A shoulder button (LB, L1), drawn as the pill it is on the pad.
fn shoulder(c: &mut Canvas, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = 12.0 * s;
    let tw = crate::text::width(label, px, 700) + 16.0 * s;
    c.rrect(x, y + 2.0 * s, tw, 20.0 * s, 10.0 * s, TRACK);
    c.rrect_line(x, y + 2.0 * s, tw, 20.0 * s, 10.0 * s, 1.0 * s, LINE);
    c.text(label, x, y + 2.0 * s, tw, 20.0 * s, px, 700, WHITE, Align::Center);
    tw
}

/// The d-pad with the arms in `lit` (`input::UP`...) bright.
fn dpad(c: &mut Canvas, x: f32, y: f32, lit: u16, s: f32) -> f32 {
    let (sz, arm) = (24.0 * s, 8.0 * s);
    let (cx, cy) = (x + sz / 2.0, y + sz / 2.0);
    c.rrect(cx - arm / 2.0, y, arm, sz, 2.0 * s, TRACK);
    c.rrect(x, cy - arm / 2.0, sz, arm, 2.0 * s, TRACK);
    let reach = sz / 2.0 - arm / 2.0;
    for (bit, dx, dy) in [(input::UP, 0.0, -1.0), (input::DOWN, 0.0, 1.0), (input::LEFT, -1.0, 0.0), (input::RIGHT, 1.0, 0.0)] {
        if lit & bit != 0 {
            let (ax, ay) = (cx + dx * reach, cy + dy * reach);
            c.rrect(ax - arm / 2.0 + 1.0 * s, ay - arm / 2.0 + 1.0 * s, arm - 2.0 * s, arm - 2.0 * s, 1.5 * s, WHITE);
        }
    }
    sz
}

/// One footer hint: what to press, then what it does.
enum Press<'a> {
    Key(&'a str),
    Shoulders(&'a str, &'a str),
    Dpad(u16),
}

/// The hints for closing, turning pages and changing the filter on `device`.
fn hints<'a>(device: Device, key: &'a str) -> [Vec<Press<'a>>; 3] {
    let (l, r) = if device == Device::PlayStation { ("L1", "R1") } else { ("LB", "RB") };
    match device {
        Device::Keys => [vec![Press::Key(key)], vec![Press::Key("PgUp"), Press::Key("PgDn")], vec![Press::Key("Tab")]],
        _ => [
            vec![Press::Shoulders(l, r), Press::Dpad(input::DOWN)],
            vec![Press::Dpad(input::LEFT | input::RIGHT)],
            vec![Press::Shoulders(l, r), Press::Dpad(input::UP)],
        ],
    }
}

/// The list.
pub fn list<'a>(lang: Lang, pack: &Pack, p: &Progress, icons: &dyn Fn(u32) -> Option<&'a Image>, st: &ListState, s: f32) -> Canvas {
    let w = i18n::words(lang);
    let pad = 22.0 * s;
    let (cw, ch, gap) = (540.0 * s, 78.0 * s, 10.0 * s);
    let head = 104.0 * s;
    let tabs = 50.0 * s;
    let foot = 56.0 * s;
    let bw = pad * 2.0 + cw * 2.0 + gap;
    let bh = head + tabs + (ch + gap) * PER_COLUMN as f32 - gap + foot + pad;
    let m = 20.0 * s; // room for the shadow
    let mut c = Canvas::new((bw + m * 2.0).ceil() as usize, (bh + m * 2.0).ceil() as usize);
    let (x0, y0) = (m, m);
    c.shadow(x0, y0 + 6.0 * s, bw, bh, 22.0 * s, 18.0 * s, SHADOW);
    c.rrect(x0, y0, bw, bh, 22.0 * s, Paint::Linear(PANEL_TOP.a(0.97), PANEL_BOTTOM.a(0.97), x0, y0, x0, y0 + bh));
    c.rrect_line(x0, y0, bw, bh, 22.0 * s, 1.2 * s, LINE);

    let all = pack.all_ids(p.items.keys().copied());
    let total = all.len();
    let got = p.unlocked_among(&all);
    let frac = if total > 0 { got as f32 / total as f32 } else { 0.0 };

    // header
    let hx = x0 + pad;
    emblem(&mut c, hx + 26.0 * s, y0 + 50.0 * s, 26.0 * s, true);
    c.text(w.title, hx + 66.0 * s, y0 + 22.0 * s, 600.0 * s, 40.0 * s, 31.0 * s, 700, WHITE, Align::Left);
    let sub = if pack.dir.is_none() {
        format!("{}  ·  {}", i18n::fill(w.n_of_m, got, total), w.no_pack)
    } else if pack.label.is_empty() {
        i18n::fill(w.n_of_m, got, total)
    } else {
        format!("{}  ·  {}", i18n::fill(w.n_of_m, got, total), pack.label)
    };
    c.text(&sub, hx + 66.0 * s, y0 + 60.0 * s, 700.0 * s, 26.0 * s, 16.0 * s, 400, GREY, Align::Left);
    // completion ring
    let (rx, ry, rr) = (x0 + bw - pad - 36.0 * s, y0 + 50.0 * s, 34.0 * s);
    c.arc(rx, ry, rr, 6.0 * s, 1.0, TRACK);
    c.arc(rx, ry, rr, 6.0 * s, frac, gold(rx - rr, ry - rr, rx + rr, ry + rr));
    c.text(&format!("{}%", (frac * 100.0).floor() as u32), rx - rr, ry - 14.0 * s, rr * 2.0, 28.0 * s, 17.0 * s, 700, WHITE, Align::Center);
    // a line under the header, gold into violet
    let ly = y0 + head - 6.0 * s;
    c.rrect(hx, ly, bw - pad * 2.0, 2.0 * s, 1.0 * s, Paint::Linear(GOLD.a(0.8), VIOLET.a(0.0), hx, ly, hx + bw - pad * 2.0, ly));

    // filter tabs
    let counts = [(Filter::All, w.all, total), (Filter::Unlocked, w.unlocked, got), (Filter::Locked, w.locked, total - got)];
    let mut tx = hx;
    let ty = y0 + head + 6.0 * s;
    for (f, name, n) in counts {
        let label = format!("{name}  {n}");
        let tw = crate::text::width(&label, 15.0 * s, 600) + 30.0 * s;
        let on = st.filter == f;
        if on {
            c.rrect(tx, ty, tw, 32.0 * s, 16.0 * s, gold(tx, ty, tx + tw, ty));
        } else {
            c.rrect_line(tx, ty, tw, 32.0 * s, 16.0 * s, 1.2 * s, Rgba(1.0, 1.0, 1.0, 0.14));
        }
        c.text(&label, tx, ty, tw, 32.0 * s, 15.0 * s, 600, if on { Rgba::hex(0x1a1720) } else { GREY }, Align::Center);
        tx += tw + 10.0 * s;
    }

    // cards
    let ids = visible(p, pack, st.filter);
    let gy = y0 + head + tabs;
    if ids.is_empty() {
        c.text(w.empty, x0, gy, bw, (ch + gap) * PER_COLUMN as f32, 20.0 * s, 400, DIM, Align::Center);
    }
    let page = st.page.min(pages(ids.len()) - 1);
    for (slot, &id) in ids.iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        let e = p.get(id);
        let done = e.unlocked();
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        // row by row, like reading
        let x = x0 + pad + (slot % 2) as f32 * (cw + gap);
        let y = gy + (slot / 2) as f32 * (ch + gap);
        let top = if done { CARD_DONE_TOP } else { CARD_TOP };
        c.rrect(x, y, cw, ch, 14.0 * s, Paint::Linear(top, CARD_BOTTOM, x, y, x, y + ch));
        c.rrect_line(x, y, cw, ch, 14.0 * s, 1.0 * s, if done { GOLD.a(0.22) } else { LINE });

        let isz = 56.0 * s;
        let (ix, iy) = (x + 11.0 * s, y + (ch - isz) / 2.0);
        let (icx, icy) = (ix + isz / 2.0, iy + isz / 2.0);
        if secret {
            c.rrect(ix, iy, isz, isz, 12.0 * s, TRACK);
            lock(&mut c, icx, icy, isz * 0.62, DIM);
        } else if let Some(img) = icons(id) {
            if done {
                c.rrect(ix - 2.5 * s, iy - 2.5 * s, isz + 5.0 * s, isz + 5.0 * s, 14.0 * s, gold(ix, iy, ix + isz, iy + isz));
            }
            c.image(img, ix, iy, isz, 12.0 * s, !done);
        } else {
            emblem(&mut c, icx, icy, isz / 2.0, done);
        }
        if done {
            let (bx, by, br) = (ix + isz - 3.0 * s, iy + isz - 3.0 * s, 10.0 * s);
            c.circle(bx, by, br + 2.5 * s, CARD_BOTTOM);
            c.circle(bx, by, br, gold(bx - br, by - br, bx + br, by + br));
            check(&mut c, bx, by, br, Rgba::hex(0x1a1720));
        }

        let tx = ix + isz + 14.0 * s;
        let right = 132.0 * s;
        let has_bar = !done && e.pct > 0 && !secret;
        // without a description the name sits in the middle (or above the bar)
        let ny = if desc.is_empty() { y + (ch - 26.0 * s) / 2.0 - if has_bar { 6.0 * s } else { 0.0 } } else { y + 12.0 * s };
        c.text(&name, tx, ny, cw - (tx - x) - right, 26.0 * s, 18.0 * s, 600, if secret { GREY } else { WHITE }, Align::Left);
        c.text(&desc, tx, y + 38.0 * s, cw - (tx - x) - 14.0 * s, 22.0 * s, 14.0 * s, 400, if secret { DIM } else { GREY }, Align::Left);
        let rx = x + cw - right - 12.0 * s;
        if done {
            c.text(&i18n::date(lang, e.unlocked_at), rx, ny, right, 26.0 * s, 13.5 * s, 600, GOLD.a(0.9), Align::Right);
        } else if e.pct > 0 && !secret {
            c.text(&format!("{}%", e.pct), rx, ny, right, 26.0 * s, 15.0 * s, 700, GREY, Align::Right);
            let (bx, by, bwid) = (tx, y + ch - 12.0 * s, cw - (tx - x) - 16.0 * s);
            c.rrect(bx, by, bwid, 4.0 * s, 2.0 * s, TRACK);
            let fw = (bwid * e.pct as f32 / 100.0).max(4.0 * s);
            c.rrect(bx, by, fw, 4.0 * s, 2.0 * s, gold(bx, by, bx + bwid, by));
        }
    }

    // footer: keys and page
    let fy = y0 + bh - pad - 30.0 * s;
    let mut kx = hx;
    for (presses, what) in hints(st.device, &st.key).into_iter().zip([w.hint_close, w.hint_pages, w.hint_filter]) {
        let y = fy + 3.0 * s;
        for p in presses {
            kx += match p {
                Press::Key(k) => keycap(&mut c, kx, y, k, s),
                Press::Shoulders(l, r) => {
                    let a = shoulder(&mut c, kx, y, l, s) + 4.0 * s;
                    a + shoulder(&mut c, kx + a, y, r, s)
                }
                Press::Dpad(lit) => dpad(&mut c, kx, y, lit, s),
            } + 5.0 * s;
        }
        kx += 3.0 * s;
        let tw = crate::text::width(what, 14.0 * s, 400);
        c.text(what, kx, fy, tw + 4.0 * s, 30.0 * s, 14.0 * s, 400, GREY, Align::Left);
        kx += tw + 26.0 * s;
    }
    c.text(&i18n::fill(w.page, page + 1, pages(ids.len())), x0 + bw - pad - 240.0 * s, fy, 240.0 * s, 30.0 * s, 14.0 * s, 600, GREY, Align::Right);
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    use std::collections::{BTreeMap, BTreeSet};

    fn pack() -> Pack {
        let mut names = BTreeMap::new();
        names.insert(1, ("One".to_string(), "first".to_string()));
        names.insert(2, ("Two".to_string(), "second".to_string()));
        Pack { dir: None, ids: vec![1, 2, 3], hidden: BTreeSet::from([2]), names, label: String::new() }
    }

    #[test]
    fn hidden_stay_secret_until_unlocked() {
        let w = i18n::words(Lang::Ru);
        let mut p = Progress::new();
        let (n, d, secret) = label(w, &pack(), &p, 2, false);
        assert!(secret && n == w.hidden_name && d == w.hidden_desc);
        assert_eq!(label(w, &pack(), &p, 2, true).0, "Two");
        p.apply(2, 100, 5);
        assert_eq!(label(w, &pack(), &p, 2, false).0, "Two");
        assert_eq!(label(w, &pack(), &p, 3, false).0, "Достижение 3");
    }

    #[test]
    fn filters_and_pages() {
        let mut p = Progress::new();
        p.apply(1, 100, 1);
        p.apply(9, 40, 1); // the pack does not know 9: shown after its own
        assert_eq!(visible(&p, &pack(), Filter::All), vec![1, 2, 3, 9]);
        assert_eq!(visible(&p, &pack(), Filter::Unlocked), vec![1]);
        assert_eq!(visible(&p, &pack(), Filter::Locked), vec![2, 3, 9]);
        assert_eq!(Filter::Locked.next(), Filter::All);
        assert_eq!((pages(0), pages(16), pages(17), pages(54)), (1, 1, 2, 4));
    }

    #[test]
    fn draws_without_a_pack_or_icons() {
        let p = Progress::new();
        let st = ListState { filter: Filter::All, page: 3, reveal_hidden: false, key: "F11".into(), device: Device::Keys };
        let c = list(Lang::En, &Pack::default(), &p, &|_| None, &st, 0.6);
        assert!(c.w > 600 && c.h > 400);
        let t = toast(i18n::words(Lang::En), "Name", None, 0, 0, 1.0);
        assert!(t.w > 500);
    }
}
