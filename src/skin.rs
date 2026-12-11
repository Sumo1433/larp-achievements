//! What every theme shares: its colours, the button glyphs and hints in the footer, and the
//! settings page. Each theme draws its own toast, header, tabs and achievement cards.
use crate::config::Theme;
use crate::gfx::{Align, Canvas, Image, Rgba};
use crate::i18n::Lang;
use crate::input::{self, Device};
use crate::pack::Pack;
use crate::progress::Progress;
use crate::ui::ListState;

/// A theme's colours.
#[derive(Clone, Copy)]
pub struct Palette {
    /// Keys, glyphs and the settings rows.
    pub chip: Rgba,
    pub line: Rgba,
    pub text: Rgba,
    pub sub: Rgba,
    pub dim: Rgba,
    pub accent: Rgba,
    /// Text on `accent`.
    pub on_accent: Rgba,
    /// A row that is picked.
    pub pick: Rgba,
    /// Corner radius of keys and rows, in units of the scale.
    pub round: f32,
}

/// The unlock toast in `theme`. `open` runs 0 to 1 while it comes in (themes that unfold use it).
#[allow(clippy::too_many_arguments)]
pub fn toast(theme: Theme, lang: Lang, id: u32, name: &str, icon: Option<&Image>, got: usize, total: usize, s: f32, open: f32) -> Canvas {
    let w = crate::i18n::words(lang);
    match theme {
        Theme::Own => crate::ui::toast(w, name, icon, got, total, s),
        Theme::Xbox => crate::xbox::toast(w, id, name, icon, s, open),
        Theme::PlayStation => crate::ps::toast(w, id, name, icon, s),
    }
}

/// The list (or the settings page) in `theme`.
pub fn list<'a>(theme: Theme, lang: Lang, pack: &Pack, p: &Progress, icons: &dyn Fn(u32) -> Option<&'a Image>, st: &ListState, s: f32) -> Canvas {
    match theme {
        Theme::Own => crate::ui::list(lang, pack, p, icons, st, s),
        Theme::Xbox => crate::xbox::list(lang, pack, p, icons, st, s),
        Theme::PlayStation => crate::ps::list(lang, pack, p, icons, st, s),
    }
}

/// A key on the keyboard.
pub fn keycap(c: &mut Canvas, pal: &Palette, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = 13.0 * s;
    let tw = crate::text::width(label, px, 700) + 14.0 * s;
    c.rrect(x, y, tw, 24.0 * s, pal.round * s, pal.chip);
    c.rrect_line(x, y, tw, 24.0 * s, pal.round * s, 1.0 * s, pal.line);
    c.text(label, x, y, tw, 24.0 * s, px, 700, pal.text, Align::Center);
    tw
}

/// A shoulder button (LB, L1), drawn as the pill it is on the pad.
fn shoulder(c: &mut Canvas, pal: &Palette, x: f32, y: f32, label: &str, s: f32) -> f32 {
    let px = 12.0 * s;
    let tw = crate::text::width(label, px, 700) + 16.0 * s;
    c.rrect(x, y + 2.0 * s, tw, 20.0 * s, 10.0 * s, pal.chip);
    c.rrect_line(x, y + 2.0 * s, tw, 20.0 * s, 10.0 * s, 1.0 * s, pal.line);
    c.text(label, x, y + 2.0 * s, tw, 20.0 * s, px, 700, pal.text, Align::Center);
    tw
}

/// The d-pad with the arms in `lit` (`input::UP`...) bright.
fn dpad(c: &mut Canvas, pal: &Palette, x: f32, y: f32, lit: u16, s: f32) -> f32 {
    let (sz, arm) = (24.0 * s, 8.0 * s);
    let (cx, cy) = (x + sz / 2.0, y + sz / 2.0);
    c.rrect(cx - arm / 2.0, y, arm, sz, 2.0 * s, pal.chip);
    c.rrect(x, cy - arm / 2.0, sz, arm, 2.0 * s, pal.chip);
    let reach = sz / 2.0 - arm / 2.0;
    for (bit, dx, dy) in [(input::UP, 0.0, -1.0), (input::DOWN, 0.0, 1.0), (input::LEFT, -1.0, 0.0), (input::RIGHT, 1.0, 0.0)] {
        if lit & bit != 0 {
            let (ax, ay) = (cx + dx * reach, cy + dy * reach);
            c.rrect(ax - arm / 2.0 + 1.0 * s, ay - arm / 2.0 + 1.0 * s, arm - 2.0 * s, arm - 2.0 * s, 1.5 * s, pal.text);
        }
    }
    sz
}

/// A face button: a letter on Xbox pads, a shape on PlayStation ones (cross, circle).
fn face(c: &mut Canvas, pal: &Palette, x: f32, y: f32, button: u16, device: Device, s: f32) -> f32 {
    let r = 12.0 * s;
    let (cx, cy) = (x + r, y + r);
    c.circle(cx, cy, r, pal.chip);
    if device == Device::PlayStation {
        let k = r * 0.42;
        match button {
            input::A => {
                c.line(cx - k, cy - k, cx + k, cy + k, 2.0 * s, pal.text);
                c.line(cx - k, cy + k, cx + k, cy - k, 2.0 * s, pal.text);
            }
            _ => {
                c.circle(cx, cy, k * 1.1, pal.text);
                c.circle(cx, cy, k * 1.1 - 2.0 * s, pal.chip);
            }
        }
    } else {
        let l = if button == input::A { "A" } else { "B" };
        c.text(l, x, y, r * 2.0, r * 2.0, 13.0 * s, 700, pal.text, Align::Center);
    }
    r * 2.0
}

/// One thing to press in a hint.
#[derive(Clone, Copy)]
enum Press<'a> {
    Key(&'a str),
    Shoulders,
    Dpad(u16),
    Face(u16),
}

/// The footer's hints: what to press, then what it does; returns where they end.
pub fn footer(c: &mut Canvas, pal: &Palette, x: f32, y: f32, st: &ListState, lang: Lang, s: f32) -> f32 {
    let w = crate::i18n::words(lang);
    let sw = crate::i18n::settings_words(lang);
    let pad = st.device != Device::Keys;
    let (l, r) = if st.device == Device::PlayStation { ("L1", "R1") } else { ("LB", "RB") };
    let close: Vec<Press> = if pad { vec![Press::Face(input::B)] } else { vec![Press::Key(&st.key)] };
    let tabs: Vec<Press> = if pad { vec![Press::Shoulders] } else { vec![Press::Key("Tab")] };
    let hints: Vec<(Vec<Press>, &str)> = if st.filter == crate::ui::Filter::Settings {
        vec![
            (if pad { vec![Press::Dpad(input::UP | input::DOWN)] } else { vec![Press::Key("\u{2191}"), Press::Key("\u{2193}")] }, sw.hint_choose),
            (if pad { vec![Press::Dpad(input::LEFT | input::RIGHT)] } else { vec![Press::Key("\u{2190}"), Press::Key("\u{2192}")] }, sw.hint_change),
            (if pad { vec![Press::Face(input::A)] } else { vec![Press::Key("Enter")] }, sw.hint_do),
            (tabs, w.hint_filter),
            (close, w.hint_close),
        ]
    } else {
        vec![
            (if pad { vec![Press::Dpad(input::LEFT | input::RIGHT)] } else { vec![Press::Key("PgUp"), Press::Key("PgDn")] }, w.hint_pages),
            (tabs, w.hint_filter),
            (close, w.hint_close),
        ]
    };
    let mut kx = x;
    for (presses, what) in hints {
        for p in presses {
            kx += match p {
                Press::Key(k) => keycap(c, pal, kx, y, k, s),
                Press::Shoulders => {
                    let a = shoulder(c, pal, kx, y, l, s) + 4.0 * s;
                    a + shoulder(c, pal, kx + a, y, r, s)
                }
                Press::Dpad(lit) => dpad(c, pal, kx, y, lit, s),
                Press::Face(b) => face(c, pal, kx, y, b, st.device, s),
            } + 5.0 * s;
        }
        kx += 3.0 * s;
        let tw = crate::text::width(what, 14.0 * s, 400);
        c.text(what, kx, y - 3.0 * s, tw + 4.0 * s, 30.0 * s, 14.0 * s, 400, pal.sub, Align::Left);
        kx += tw + 24.0 * s;
    }
    kx
}

/// One line of the settings page.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub label: String,
    pub value: String,
    /// Done with A / Enter rather than changed with left and right.
    pub action: bool,
}

/// The settings page as the player sees it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsView {
    pub rows: Vec<Row>,
    pub sel: usize,
    /// A line under the rows: a question to confirm, or what just happened.
    pub note: String,
}

/// The settings rows in the area (x, y, w, h).
#[allow(clippy::too_many_arguments)]
pub fn settings_body(c: &mut Canvas, pal: &Palette, x: f32, y: f32, w: f32, h: f32, v: &SettingsView, s: f32) {
    let rh = 46.0 * s;
    let gap = 4.0 * s;
    let col = w * 0.42;
    for (i, row) in v.rows.iter().enumerate() {
        let ry = y + i as f32 * (rh + gap);
        if ry + rh > y + h - 40.0 * s {
            break;
        }
        let on = i == v.sel;
        if on {
            c.rrect(x, ry, w, rh, pal.round * s, pal.pick);
            c.rrect_line(x, ry, w, rh, pal.round * s, 1.5 * s, pal.accent);
        }
        c.text(&row.label, x + 18.0 * s, ry, col, rh, 16.5 * s, if on { 700 } else { 500 }, if on { pal.text } else { pal.sub }, Align::Left);
        let vx = x + col;
        let vw = w - col - 18.0 * s;
        if row.action {
            let tw = crate::text::width(&row.value, 15.0 * s, 700) + 28.0 * s;
            let bx = vx + vw - tw;
            if on {
                c.rrect(bx, ry + 8.0 * s, tw, rh - 16.0 * s, pal.round * s, pal.accent);
            } else {
                c.rrect_line(bx, ry + 8.0 * s, tw, rh - 16.0 * s, pal.round * s, 1.2 * s, pal.line);
            }
            c.text(&row.value, bx, ry, tw, rh, 15.0 * s, 700, if on { pal.on_accent } else { pal.sub }, Align::Center);
        } else {
            let arrows = if on { 26.0 * s } else { 0.0 };
            c.text(&row.value, vx, ry, vw - arrows, rh, 16.0 * s, 600, pal.text, Align::Right);
            if on {
                let ax = vx + vw - 12.0 * s;
                let ay = ry + rh / 2.0;
                let tw = crate::text::width(&row.value, 16.0 * s, 600);
                // < before the value, > after it
                chevron(c, vx + vw - arrows - tw - 16.0 * s, ay, -1.0, pal.accent, s);
                chevron(c, ax, ay, 1.0, pal.accent, s);
            }
        }
    }
    if !v.note.is_empty() {
        c.text(&v.note, x, y + h - 34.0 * s, w, 30.0 * s, 15.0 * s, 600, pal.accent, Align::Center);
    }
}

fn chevron(c: &mut Canvas, x: f32, y: f32, dir: f32, col: Rgba, s: f32) {
    let k = 5.0 * s;
    c.line(x - dir * k * 0.5, y - k, x + dir * k * 0.5, y, 2.2 * s, col);
    c.line(x + dir * k * 0.5, y, x - dir * k * 0.5, y + k, 2.2 * s, col);
}

/// A trophy (cup, handles, stem, base) sized to a circle of radius `r`; `bg` cuts the handles.
pub fn trophy(c: &mut Canvas, cx: f32, cy: f32, r: f32, fg: Rgba, bg: Rgba) {
    for side in [-1.0, 1.0] {
        c.circle(cx + side * 0.36 * r, cy - 0.22 * r, 0.2 * r, fg);
        c.circle(cx + side * 0.36 * r, cy - 0.22 * r, 0.1 * r, bg);
    }
    c.rrect(cx - 0.36 * r, cy - 0.5 * r, 0.72 * r, 0.62 * r, 0.3 * r, fg);
    c.rrect(cx - 0.36 * r, cy - 0.5 * r, 0.72 * r, 0.2 * r, 0.0, fg);
    c.rrect(cx - 0.07 * r, cy + 0.05 * r, 0.14 * r, 0.3 * r, 0.0, fg);
    c.rrect(cx - 0.3 * r, cy + 0.32 * r, 0.6 * r, 0.14 * r, 0.04 * r, fg);
}

/// Achievements on one page of the list in `theme`.
pub fn per_page(theme: Theme) -> usize {
    match theme {
        Theme::Own => crate::ui::PER_PAGE,
        Theme::Xbox => crate::xbox::PER_PAGE,
        Theme::PlayStation => crate::ps::PER_PAGE,
    }
}

/// Pages of the list in `theme` for `count` achievements.
pub fn pages(theme: Theme, count: usize) -> usize {
    count.div_ceil(per_page(theme)).max(1)
}

/// How long the toast takes to come in, in seconds.
pub fn toast_in(theme: Theme) -> f32 {
    match theme {
        Theme::Xbox => 0.75,
        Theme::PlayStation => 0.25,
        Theme::Own => 0.3,
    }
}
