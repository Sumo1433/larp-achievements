// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The theme in the spirit of the PlayStation 5: deep night-blue, white type, a small dark card
//! in the top right corner, one long list of rows with a cup of its tier (bronze, silver,
//! gold) on each. The tiers are the mod's own, from the gamerscore. Drawn by the mod: no logos
//! or art of the platform.
use crate::gfx::{Align, Canvas, Image, Paint, Rgba};
use crate::i18n::{self, Lang, Words};
use crate::pack::Pack;
use crate::progress::Progress;
use crate::skin::{self, Palette};
use crate::ui::{label, visible, Filter, ListState};

const BG_TOP: Rgba = Rgba::hex(0x101625);
const BG_BOTTOM: Rgba = Rgba::hex(0x182c47);
const CARD: Rgba = Rgba(1.0, 1.0, 1.0, 0.055);
const CARD_DONE: Rgba = Rgba(1.0, 1.0, 1.0, 0.085);
const TOAST: Rgba = Rgba::hex(0x232428);
const CHIP: Rgba = Rgba(1.0, 1.0, 1.0, 0.14);
const WHITE: Rgba = Rgba::hex(0xffffff);
const GREY: Rgba = Rgba::hex(0xb3b8c6);
const DIM: Rgba = Rgba::hex(0x6a7186);
const BLUE: Rgba = Rgba::hex(0x3d8bff);

const BRONZE: Rgba = Rgba::hex(0xd08a55);
const SILVER: Rgba = Rgba::hex(0xc5ccd8);
const GOLD: Rgba = Rgba::hex(0xf0c75e);
const PLATINUM: Rgba = Rgba::hex(0xa9d4ff);

const PAL: Palette = Palette {
    chip: CHIP,
    line: Rgba(1.0, 1.0, 1.0, 0.16),
    text: WHITE,
    sub: GREY,
    dim: DIM,
    accent: WHITE,
    on_accent: Rgba::hex(0x0b1020),
    pick: Rgba(1.0, 1.0, 1.0, 0.10),
    round: 8.0,
};

pub fn palette() -> Palette {
    PAL
}

pub const PER_PAGE: usize = 8;

/// The tier of an achievement, from its gamerscore: 40 and up gold, 20 and up silver.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tier {
    Bronze,
    Silver,
    Gold,
}

pub fn tier(id: u32) -> Tier {
    match crate::xbox::score(id) {
        g if g >= 40 => Tier::Gold,
        g if g >= 20 => Tier::Silver,
        _ => Tier::Bronze,
    }
}

fn tier_colour(t: Tier) -> Rgba {
    match t {
        Tier::Bronze => BRONZE,
        Tier::Silver => SILVER,
        Tier::Gold => GOLD,
    }
}

/// A tier cup: the trophy shape in the tier's metal, shaded top to bottom.
fn cup(c: &mut Canvas, cx: f32, cy: f32, r: f32, col: Rgba, lit: bool, bg: Rgba) {
    let col = if lit { col } else { col.mix(DIM, 0.75).a(0.8) };
    skin::trophy_paint(
        c,
        cx,
        cy,
        r,
        Paint::Linear(
            col.mix(WHITE, 0.5),
            col.mix(BG_TOP, 0.28),
            cx - r,
            cy - r,
            cx + r,
            cy + r,
        ),
        bg,
    );
}

/// The unlock toast: a small dark card with the icon, the tier's cup, "unlocked" and the name.
pub fn toast(w: &Words, id: u32, name: &str, icon: Option<&Image>, s: f32) -> Canvas {
    let (bw, bh) = (440.0 * s, 84.0 * s);
    let m = 12.0 * s;
    let mut c = Canvas::new(
        (bw + m * 2.0).ceil() as usize,
        (bh + m * 2.0).ceil() as usize,
    );
    c.shadow(
        m,
        m + 3.0 * s,
        bw,
        bh,
        12.0 * s,
        10.0 * s,
        Rgba(0.0, 0.0, 0.0, 0.45),
    );
    c.rrect(
        m,
        m,
        bw,
        bh,
        12.0 * s,
        Paint::Linear(Rgba::hex(0x353841).a(0.98), TOAST.a(0.98), m, m, m, m + bh),
    );
    c.rrect_line(m, m, bw, bh, 12.0 * s, 1.0 * s, Rgba(1.0, 1.0, 1.0, 0.07));
    let sz = 60.0 * s;
    let (ix, iy) = (m + 12.0 * s, m + (bh - sz) / 2.0);
    match icon {
        Some(img) => c.image(img, ix, iy, sz, 6.0 * s, false),
        None => {
            c.rrect(ix, iy, sz, sz, 6.0 * s, Rgba::hex(0x30323a));
            cup(
                &mut c,
                ix + sz / 2.0,
                iy + sz / 2.0,
                sz * 0.42,
                tier_colour(tier(id)),
                true,
                Rgba::hex(0x30323a),
            );
        }
    }
    let tx = ix + sz + 14.0 * s;
    let tw = m + bw - tx - 14.0 * s;
    cup(
        &mut c,
        tx + 9.0 * s,
        m + 27.0 * s,
        9.0 * s,
        tier_colour(tier(id)),
        true,
        TOAST,
    );
    c.text(
        w.unlocked_toast,
        tx + 22.0 * s,
        m + 14.0 * s,
        tw - 22.0 * s,
        26.0 * s,
        14.0 * s,
        400,
        GREY,
        Align::Left,
    );
    c.text(
        name,
        tx,
        m + 40.0 * s,
        tw,
        30.0 * s,
        18.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    c
}

/// A compact right-hand card slides in, with a small metallic glint on the cup.
pub fn toast_motion(
    w: &Words,
    id: u32,
    name: &str,
    icon: Option<&Image>,
    s: f32,
    open: f32,
) -> Canvas {
    let mut c = toast(w, id, name, icon, s);
    let phase = (open * 0.25 / 3.4 - 0.14).rem_euclid(1.0);
    let light = (1.0 - ((phase - 0.32) / 0.12).abs()).max(0.0);
    let cx = 107.0 * s;
    let cy = 35.0 * s;
    c.line(
        cx - 4.0 * s,
        cy,
        cx + 4.0 * s,
        cy,
        1.2 * s,
        WHITE.a(light * 0.9),
    );
    c.line(
        cx,
        cy - 4.0 * s,
        cx,
        cy + 4.0 * s,
        1.2 * s,
        WHITE.a(light * 0.9),
    );
    let t = skin::ease(open);
    c.reveal(t, (1.0 - t) * 32.0 * s, 0.0, 1.0)
}

/// The list: title and the share earned with a bar, cups counted by tier, pill tabs, one column
/// of rows; or the settings.
pub fn list<'a>(
    lang: Lang,
    pack: &Pack,
    p: &Progress,
    icons: &dyn Fn(u32) -> Option<&'a Image>,
    st: &ListState,
    s: f32,
) -> Canvas {
    let w = i18n::words(lang);
    let pad = 30.0 * s;
    let (rw, rh, gap) = (1040.0 * s, 74.0 * s, 8.0 * s);
    let head = 128.0 * s;
    let tabs = 56.0 * s;
    let foot = 52.0 * s;
    let bw = pad * 2.0 + rw;
    let body = (rh + gap) * PER_PAGE as f32 - gap;
    let bh = head + tabs + body + foot + pad;
    let mut c = Canvas::new(bw.ceil() as usize, bh.ceil() as usize);
    c.rrect(
        0.0,
        0.0,
        bw,
        bh,
        16.0 * s,
        Paint::Linear(BG_TOP.a(0.98), BG_BOTTOM.a(0.98), 0.0, 0.0, 0.0, bh),
    );

    let all = pack.all_ids(p.items.keys().copied());
    let total = all.len();
    let got = p.unlocked_among(&all);
    let frac = if total > 0 {
        got as f32 / total as f32
    } else {
        0.0
    };

    // header: title, then cups by tier; the share earned large on the right with its bar
    c.text(
        w.title,
        pad,
        22.0 * s,
        560.0 * s,
        44.0 * s,
        32.0 * s,
        700,
        WHITE,
        Align::Left,
    );
    let mut cx = pad;
    let cy = 88.0 * s;
    let all_done = total > 0 && got == total;
    cup(
        &mut c,
        cx + 11.0 * s,
        cy,
        12.0 * s,
        PLATINUM,
        all_done,
        BG_TOP,
    );
    cx += 30.0 * s;
    c.text(
        if all_done { "1" } else { "0" },
        cx,
        cy - 13.0 * s,
        40.0 * s,
        26.0 * s,
        16.0 * s,
        600,
        GREY,
        Align::Left,
    );
    cx += 34.0 * s;
    for t in [Tier::Gold, Tier::Silver, Tier::Bronze] {
        let of_tier: Vec<u32> = all.iter().copied().filter(|&id| tier(id) == t).collect();
        let n = of_tier.iter().filter(|&&id| p.get(id).unlocked()).count();
        cup(
            &mut c,
            cx + 11.0 * s,
            cy,
            12.0 * s,
            tier_colour(t),
            true,
            BG_TOP,
        );
        cx += 30.0 * s;
        let text = format!("{n}/{}", of_tier.len());
        let tw = crate::text::width(&text, 16.0 * s, 600);
        c.text(
            &text,
            cx,
            cy - 13.0 * s,
            tw + 4.0 * s,
            26.0 * s,
            16.0 * s,
            600,
            GREY,
            Align::Left,
        );
        cx += tw + 24.0 * s;
    }
    let pct = format!("{}%", (frac * 100.0).floor() as u32);
    c.text(
        &pct,
        bw - pad - 300.0 * s,
        18.0 * s,
        300.0 * s,
        52.0 * s,
        40.0 * s,
        300,
        WHITE,
        Align::Right,
    );
    let (bx, by, bl) = (bw - pad - 300.0 * s, 80.0 * s, 300.0 * s);
    c.rrect(bx, by, bl, 6.0 * s, 3.0 * s, CHIP);
    if frac > 0.0 {
        c.rrect(
            bx,
            by,
            (bl * frac * skin::fill_motion(st)).max(6.0 * s),
            6.0 * s,
            3.0 * s,
            WHITE,
        );
    }
    c.text(
        &i18n::fill(w.n_of_m, got, total),
        bx,
        by + 10.0 * s,
        bl,
        22.0 * s,
        14.0 * s,
        400,
        GREY,
        Align::Right,
    );

    c.mark_underlay();
    skin::tabs(&mut c, &PAL, lang, total, got, st, pad, head, rw, 0, s);

    let ids = visible(p, pack, st.filter);
    let gy = head + tabs;
    let page = st.page.min(ids.len().div_ceil(PER_PAGE).max(1) - 1);
    if st.filter == Filter::Settings {
        skin::settings_motion(&mut c, &PAL, pad, gy, rw, body, st, s);
    } else if st.filter == Filter::Hundred {
        skin::hundred_body(&mut c, &PAL, pad, gy, rw, body, &st.hundred, lang, icons, s);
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
        let arrive = skin::row_motion(st, slot);
        let (x, y) = (
            pad,
            gy + slot as f32 * (rh + gap) + (1.0 - arrive) * 14.0 * s,
        );
        c.opacity(arrive);
        c.rrect(x, y + 2.0 * s, rw, rh, 10.0 * s, Rgba(0.0, 0.0, 0.0, 0.13));
        c.rrect(
            x,
            y,
            rw,
            rh,
            10.0 * s,
            Paint::Linear(
                if done { CARD_DONE } else { CARD },
                Rgba(1.0, 1.0, 1.0, 0.015),
                x,
                y,
                x,
                y + rh,
            ),
        );
        c.rrect_line(
            x,
            y,
            rw,
            rh,
            10.0 * s,
            1.0 * s,
            Paint::Linear(WHITE.a(0.12), WHITE.a(0.025), x, y, x, y + rh),
        );
        let sz = 58.0 * s;
        let (ix, iy) = (x + 8.0 * s, y + (rh - sz) / 2.0);
        match icons(id).filter(|_| !secret) {
            Some(img) => c.image(img, ix, iy, sz, 6.0 * s, !done),
            None => {
                c.rrect(ix, iy, sz, sz, 6.0 * s, Rgba(1.0, 1.0, 1.0, 0.07));
                cup(
                    &mut c,
                    ix + sz / 2.0,
                    iy + sz / 2.0,
                    sz * 0.4,
                    tier_colour(tier(id)),
                    done,
                    BG_TOP,
                );
            }
        }
        let tx = ix + sz + 16.0 * s;
        let right = 190.0 * s;
        c.text(
            &name,
            tx,
            y + 10.0 * s,
            rw - (tx - x) - right,
            28.0 * s,
            17.5 * s,
            700,
            if done || !secret { WHITE } else { GREY },
            Align::Left,
        );
        c.text(
            &desc,
            tx,
            y + 38.0 * s,
            rw - (tx - x) - right,
            22.0 * s,
            14.0 * s,
            400,
            GREY,
            Align::Left,
        );
        // the tier's cup, and under it when it was earned or how far along it is
        let (kx, kr) = (x + rw - 30.0 * s, 13.0 * s);
        cup(
            &mut c,
            kx,
            y + 24.0 * s,
            kr,
            tier_colour(tier(id)),
            done,
            BG_BOTTOM,
        );
        let sub = if done {
            i18n::date(lang, e.unlocked_at)
        } else if e.pct > 0 && !secret {
            crate::ui::progress_text(id, e.pct, lang)
        } else {
            String::new()
        };
        c.text(
            &sub,
            x + rw - right - 12.0 * s,
            y + 42.0 * s,
            right,
            22.0 * s,
            13.0 * s,
            400,
            if done { GREY } else { DIM },
            Align::Right,
        );
        if !done && e.pct > 0 && !secret {
            let (bx, by, bwid) = (tx, y + rh - 10.0 * s, rw - (tx - x) - right);
            c.rrect(bx, by, bwid, 3.0 * s, 1.5 * s, CHIP);
            c.rrect(
                bx,
                by,
                (bwid * e.pct as f32 / 100.0 * skin::fill_motion(st)).max(3.0 * s),
                3.0 * s,
                1.5 * s,
                BLUE,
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
            14.0 * s,
            600,
            GREY,
            Align::Right,
        );
    }
    skin::finish_list(c, st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiers_follow_the_gamerscore() {
        assert_eq!(
            (tier(1), tier(2), tier(13), tier(99)),
            (Tier::Bronze, Tier::Silver, Tier::Gold, Tier::Bronze)
        );
    }
}
