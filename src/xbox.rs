// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The theme in the spirit of the Xbox console: flat graphite, green for what is earned, the
//! gamerscore, a toast that pops a circle and unfolds into a pill, pivots for tabs.
//! Drawn by the mod: no logos or art of the platform.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::pack::Pack;
use crate::progress::Progress;
use crate::skin::{self, Palette};
use crate::ui::{label, visible, Filter, ListState};

const GREEN: Rgba = Rgba::hex(0x107c10);
const GREEN_LIGHT: Rgba = Rgba::hex(0x45b649);
const PANEL: Rgba = Rgba::hex(0x1b1b1c);
const TOAST: Rgba = Rgba::hex(0x252526);
const CARD: Rgba = Rgba::hex(0x2c2c2e);
const CHIP: Rgba = Rgba::hex(0x3c3c3f);
const WHITE: Rgba = Rgba::hex(0xffffff);
const NAME: Rgba = Rgba::hex(0xe4e4e8);
const GREY: Rgba = Rgba::hex(0xa9a9b0);
const DIM: Rgba = Rgba::hex(0x6e6e75);

const PAL: Palette = Palette {
    chip: CHIP,
    line: Rgba(1.0, 1.0, 1.0, 0.10),
    text: WHITE,
    sub: GREY,
    dim: DIM,
    accent: GREEN_LIGHT,
    on_accent: Rgba::hex(0x111111),
    pick: Rgba(0.27, 0.71, 0.29, 0.14),
    round: 4.0,
};

pub fn palette() -> Palette {
    PAL
}

pub const PER_COLUMN: usize = 8;
pub const PER_PAGE: usize = PER_COLUMN * 2;

/// Gamerscore by id (index + 1), 1000 in all.
const SCORES: [u32; 54] = [
    5, 20, 20, 20, 20, 50, 10, 25, 15, 15, 25, 25, 100, 40, 20, 40, 15, 20, 10, 10, 15, 15, 15, 30,
    20, 15, 10, 15, 30, 30, 5, 20, 20, 20, 10, 10, 10, 10, 40, 10, 20, 20, 5, 5, 5, 5, 5, 5, 5, 5,
    20, 15, 15, 15,
];

pub fn score(id: u32) -> u32 {
    SCORES
        .get((id as usize).wrapping_sub(1))
        .copied()
        .unwrap_or(0)
}

fn medal(c: &mut Canvas, cx: f32, cy: f32, r: f32) {
    c.circle(cx, cy, r, GREEN);
    skin::trophy(c, cx, cy, r, WHITE, GREEN);
}

fn check(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba) {
    let t = 0.26 * r;
    c.line(cx - 0.45 * r, cy, cx - 0.12 * r, cy + 0.33 * r, t, col);
    c.line(
        cx - 0.12 * r,
        cy + 0.33 * r,
        cx + 0.48 * r,
        cy - 0.3 * r,
        t,
        col,
    );
}

fn ease_out(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// A pop that overshoots a little and settles.
fn ease_back(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0) - 1.0;
    1.0 + 2.7 * t * t * t + 1.7 * t * t
}

/// The unlock toast: the circle pops in (`open` up to 0.3), then the pill unfolds to the right
/// (`open` goes past 1 while the toast stays up)
/// with "unlocked" over "N G · name".
pub fn toast(w: &Words, id: u32, name: &str, icon: Option<&Image>, s: f32, open: f32) -> Canvas {
    let d = 84.0 * s;
    let line = match score(id) {
        0 => name.to_string(),
        g => format!("{g} G  \u{00b7}  {name}"),
    };
    let text_w = crate::text::width(&line, 19.0 * s, 700).max(crate::text::width(
        w.unlocked_toast,
        15.0 * s,
        600,
    ));
    let bw = (d + 14.0 * s + text_w + d * 0.45).clamp(420.0 * s, 720.0 * s);
    let mut c = Canvas::new(bw.ceil() as usize, d.ceil() as usize);
    let pop = ease_back(open / 0.3);
    let unfold = ease_out((open - 0.3) / 0.7);
    let pw = d + (bw - d) * unfold;

    if unfold > 0.0 {
        c.rrect(
            0.0,
            0.0,
            pw,
            d,
            d / 2.0,
            Paint::Linear(Rgba::hex(0x333b34), TOAST, 0.0, 0.0, pw, d),
        );
        c.rrect_line(
            0.0,
            0.0,
            pw,
            d,
            d / 2.0,
            1.0 * s,
            Paint::Linear(WHITE.a(0.17), WHITE.a(0.025), 0.0, 0.0, 0.0, d),
        );
        let tx = d + 12.0 * s;
        let tw = bw - tx - d * 0.4;
        c.text(
            w.unlocked_toast,
            tx,
            14.0 * s,
            tw,
            26.0 * s,
            15.0 * s,
            600,
            GREY,
            Align::Left,
        );
        c.text(
            &line,
            tx,
            40.0 * s,
            tw,
            30.0 * s,
            19.0 * s,
            700,
            WHITE,
            Align::Left,
        );
        c.sheen(
            0.0,
            0.0,
            pw,
            d,
            d / 2.0,
            (open * 0.5 - 0.4).max(0.0) / 3.5,
            0.12,
        );
        c.clip_rrect(0.0, 0.0, pw, d, d / 2.0);
    }
    let r = (d / 2.0 - 6.0 * s) * pop;
    if r > 0.5 {
        let cx = d / 2.0;
        match icon {
            Some(img) => {
                c.circle(cx, cx, r + 3.0 * s, GREEN);
                c.image(img, cx - r, cx - r, r * 2.0, r, false);
            }
            None => medal(&mut c, cx, cx, r),
        }
    }
    c
}

/// The list: trophy, title, gamerscore and a green bar, pivots, two columns of tiles; or the
/// settings.
pub fn list<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    let w = i18n::words(lang);
    let pad = 26.0 * s;
    let (cw, ch, gap) = (540.0 * s, 74.0 * s, 8.0 * s);
    let head = 104.0 * s;
    let tabs = 54.0 * s;
    let foot = 52.0 * s;
    let bw = pad * 2.0 + cw * 2.0 + gap;
    let body = (ch + gap) * PER_COLUMN as f32 - gap;
    let bh = head + tabs + body + foot + pad;
    let mut c = Canvas::new(bw.ceil() as usize, bh.ceil() as usize);
    c.rrect(
        0.0,
        0.0,
        bw,
        bh,
        8.0 * s,
        Paint::Linear(
            Rgba::hex(0x242928).a(0.98),
            PANEL.a(0.98),
            0.0,
            0.0,
            bw * 0.4,
            bh,
        ),
    );

    c.rrect_line(
        0.5 * s,
        0.5 * s,
        bw - s,
        bh - s,
        8.0 * s,
        1.0 * s,
        Paint::Linear(WHITE.a(0.16), WHITE.a(0.025), 0.0, 0.0, 0.0, bh),
    );

    let all = pack.all_ids(p.items.keys().copied());
    let total = all.len();
    let got = p.unlocked_among(&all);
    let max_g: u32 = all.iter().map(|&id| score(id)).sum();
    let got_g: u32 = all
        .iter()
        .filter(|&&id| p.get(id).unlocked())
        .map(|&id| score(id))
        .sum();

    // header: trophy, title, counts; the gamerscore on the right
    medal(&mut c, pad + 24.0 * s, 44.0 * s, 24.0 * s);
    c.text(
        w.title,
        pad + 62.0 * s,
        16.0 * s,
        560.0 * s,
        40.0 * s,
        28.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    c.text(
        &i18n::fill(w.n_of_m, got, total),
        pad + 62.0 * s,
        52.0 * s,
        560.0 * s,
        24.0 * s,
        15.0 * s,
        400,
        GREY,
        Align::Left,
    );
    if max_g > 0 {
        let g = format!("{got_g} / {max_g} G");
        c.text(
            &g,
            bw - pad - 400.0 * s,
            20.0 * s,
            400.0 * s,
            40.0 * s,
            26.0 * s,
            700,
            WHITE,
            Align::Right,
        );
    }
    let pct = (got * 100).checked_div(total).unwrap_or(0);
    c.text(
        &format!("{pct}%"),
        bw - pad - 400.0 * s,
        54.0 * s,
        400.0 * s,
        22.0 * s,
        15.0 * s,
        600,
        GREY,
        Align::Right,
    );
    let lw = bw - pad * 2.0;
    let ly = 86.0 * s;
    c.rrect(pad, ly, lw, 4.0 * s, 2.0 * s, CHIP);
    let frac = if max_g > 0 {
        got_g as f32 / max_g as f32
    } else if total > 0 {
        got as f32 / total as f32
    } else {
        0.0
    };
    if frac > 0.0 {
        c.rrect(
            pad,
            ly,
            (lw * frac * skin::fill_motion(st)).max(4.0 * s),
            4.0 * s,
            2.0 * s,
            GREEN_LIGHT,
        );
    }

    c.mark_underlay();
    skin::tabs(
        &mut c,
        &PAL,
        lang,
        total,
        got,
        st,
        pad,
        head + 4.0 * s,
        lw,
        1,
        s,
    );

    let ids = visible(p, pack, st.filter);
    let gy = head + tabs;
    let page = st.page.min(ids.len().div_ceil(PER_PAGE).max(1) - 1);
    if st.filter == Filter::Settings {
        skin::settings_motion(&mut c, &PAL, pad, gy, lw, body, st, s);
    } else if st.filter == Filter::Hundred {
        skin::hundred_body(&mut c, &PAL, pad, gy, lw, body, &st.hundred, lang, icons, s);
    } else if ids.is_empty() {
        c.text(
            w.empty,
            0.0,
            gy,
            bw,
            body,
            20.0 * s,
            400,
            GREY,
            Align::Center,
        );
    }
    for (slot, &id) in ids.iter().skip(page * PER_PAGE).take(PER_PAGE).enumerate() {
        let e = p.get(id);
        let done = e.unlocked();
        let (name, desc, secret) = label(w, pack, p, id, st.reveal_hidden);
        let x = pad + (slot % 2) as f32 * (cw + gap);
        let arrive = skin::row_motion(st, slot / 2);
        let y = gy + (slot / 2) as f32 * (ch + gap) + (1.0 - arrive) * 12.0 * s;
        c.opacity(arrive);
        c.rrect(x, y + 2.0 * s, cw, ch, 4.0 * s, Rgba(0.0, 0.0, 0.0, 0.18));
        c.rrect(
            x,
            y,
            cw,
            ch,
            4.0 * s,
            Paint::Linear(
                if done { Rgba::hex(0x2c382d) } else { CARD },
                Rgba::hex(0x222425),
                x,
                y,
                x,
                y + ch,
            ),
        );
        c.rrect_line(
            x,
            y,
            cw,
            ch,
            4.0 * s,
            1.0 * s,
            Paint::Linear(WHITE.a(0.10), WHITE.a(0.02), x, y, x, y + ch),
        );
        let sz = 58.0 * s;
        let (ix, iy) = (x + 8.0 * s, y + (ch - sz) / 2.0);
        let (icx, icy) = (ix + sz / 2.0, iy + sz / 2.0);
        match icons(id).filter(|_| !secret) {
            Some(img) => c.image(img, ix, iy, sz, 2.0 * s, !done),
            None => {
                c.rrect(ix, iy, sz, sz, 2.0 * s, if done { GREEN } else { CHIP });
                skin::trophy(
                    &mut c,
                    icx,
                    icy,
                    sz * 0.42,
                    if done { WHITE } else { DIM },
                    if done { GREEN } else { CHIP },
                );
            }
        }
        if done {
            let (bx, by, br) = (ix + sz - 3.0 * s, iy + sz - 3.0 * s, 9.0 * s);
            c.circle(bx, by, br + 2.0 * s, CARD);
            c.circle(bx, by, br, GREEN);
            check(&mut c, bx, by, br, WHITE);
        }
        let tx = ix + sz + 14.0 * s;
        let right = 76.0 * s;
        c.text(
            &name,
            tx,
            y + 9.0 * s,
            cw - (tx - x) - right,
            26.0 * s,
            17.0 * s,
            700,
            if done { WHITE } else { NAME },
            Align::Left,
        );
        c.text(
            &desc,
            tx,
            y + 35.0 * s,
            cw - (tx - x) - 164.0 * s,
            20.0 * s,
            13.5 * s,
            400,
            GREY,
            Align::Left,
        );
        let g = score(id);
        if g > 0 {
            c.text(
                &format!("{g} G"),
                x + cw - right - 12.0 * s,
                y + 9.0 * s,
                right,
                26.0 * s,
                15.5 * s,
                700,
                if done { GREEN_LIGHT } else { GREY },
                Align::Right,
            );
        }
        if !done && e.pct > 0 && !secret {
            let (bx, by, bwid) = (tx, y + ch - 11.0 * s, cw - (tx - x) - 14.0 * s);
            c.rrect(bx, by, bwid, 4.0 * s, 2.0 * s, CHIP);
            c.rrect(
                bx,
                by,
                (bwid * e.pct as f32 / 100.0 * skin::fill_motion(st)).max(4.0 * s),
                4.0 * s,
                2.0 * s,
                GREEN_LIGHT,
            );
            let t = crate::ui::progress_text(id, e.pct, lang);
            c.text(
                &t,
                x + cw - 176.0 * s,
                y + 35.0 * s,
                164.0 * s,
                20.0 * s,
                13.5 * s,
                600,
                GREY,
                Align::Right,
            );
        } else if done {
            let date = i18n::date(lang, e.unlocked_at);
            c.text(
                &date,
                x + cw - 200.0 * s - 12.0 * s,
                y + ch - 26.0 * s,
                200.0 * s,
                20.0 * s,
                12.5 * s,
                400,
                DIM,
                Align::Right,
            );
        }
        c.opacity(1.0);
    }

    let fy = bh - pad - 28.0 * s;
    skin::footer(&mut c, &PAL, pad, fy, st, lang, s);
    if !matches!(st.filter, Filter::Settings | Filter::Hundred) {
        let pages = ids.len().div_ceil(PER_PAGE).max(1);
        c.text(
            &i18n::fill(w.page, page + 1, pages),
            bw - pad - 240.0 * s,
            fy - 3.0 * s,
            240.0 * s,
            30.0 * s,
            14.5 * s,
            600,
            GREY,
            Align::Right,
        );
    }
    skin::finish_list(c, st)
}

#[cfg(test)]
mod tests {
    #[test]
    fn gamerscore_adds_up() {
        assert_eq!(super::SCORES.iter().sum::<u32>(), 1000);
        assert_eq!(
            (super::score(0), super::score(13), super::score(55)),
            (0, 100, 0)
        );
    }
}
