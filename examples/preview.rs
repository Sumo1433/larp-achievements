//! Draws the toast and the list to PNG files, to look at the design without the game.
//!
//! `cargo run --release --example preview -- <out folder> [pack folder] [language]`
//! On Windows the text is drawn as in the game; elsewhere a system font (Noto Sans or DejaVu
//! Sans) stands in for Segoe UI.

fn main() {
    use achievements::gfx::{Canvas, Image};
    use achievements::i18n::{self, Lang};
    use achievements::progress::Progress;
    use achievements::input::Device;
    use achievements::config::{Config, Theme};
    use achievements::skin;
    use achievements::ui::{self, Filter, ListState};
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().expect("output folder"));
    let pack_dir = args.get(1).filter(|a| !a.is_empty()).map(PathBuf::from);
    let lang = args.get(2).and_then(|t| Lang::from_tag(t)).unwrap_or(Lang::Ru);
    std::fs::create_dir_all(&out).unwrap();
    let pack = achievements::pack::load(pack_dir.as_deref(), lang);

    // a played game: story start, some side content, a few half-way
    let mut p = Progress::from_text(
        "1 100 1796100000\n2 100 1796180000\n7 100 1796190000\n14 36 0\n15 100 1796200000\n19 100 1796210000\n\
         27 60 0\n29 33 0\n30 41 0\n31 100 1796220000\n34 74 0\n43 100 1796230000\n52 18 0\n53 100 1796240000\n",
    );
    p.apply(20, 100, 1796250000);

    let mut icons: HashMap<u32, Option<Image>> = HashMap::new();
    // optional fourth argument: a folder of icons named <id>.png, as get-icons.bat makes them
    let own = args.get(3).map(PathBuf::from).unwrap_or_else(|| out.join("no-own-icons"));
    for id in pack.all_ids(p.items.keys().copied()) {
        icons.insert(id, pack.icon_path(&own, id).and_then(|f| achievements::icons::load(&f)));
    }
    let icon = |id: u32| icons.get(&id).and_then(Option::as_ref);

    // a dim, blurred-looking "game" behind, so the alpha reads as it does in the game
    let backdrop = |c: &Canvas| -> Vec<u8> {
        let mut bg = Vec::with_capacity(c.w * c.h * 4);
        for y in 0..c.h {
            for x in 0..c.w {
                let t = (x as f32 / c.w as f32 + y as f32 / c.h as f32) / 2.0;
                let r = 40.0 + 60.0 * t;
                let g = 70.0 + 40.0 * (1.0 - t);
                let b = 90.0 + 50.0 * t;
                bg.extend_from_slice(&[r as u8, g as u8, b as u8, 255]);
            }
        }
        let fg = c.rgba();
        for i in 0..c.w * c.h {
            let a = fg[i * 4 + 3] as f32 / 255.0;
            for k in 0..3 {
                bg[i * 4 + k] = (fg[i * 4 + k] as f32 * a + bg[i * 4 + k] as f32 * (1.0 - a)) as u8;
            }
        }
        bg
    };
    let save = |c: &Canvas, name: &str| {
        let path: &Path = &out.join(name);
        let f = std::fs::File::create(path).unwrap();
        let mut e = png::Encoder::new(std::io::BufWriter::new(f), c.w as u32, c.h as u32);
        e.set_color(png::ColorType::Rgba);
        e.set_depth(png::BitDepth::Eight);
        e.write_header().unwrap().write_image_data(&backdrop(c)).unwrap();
        println!("{}", path.display());
    };

    let w = i18n::words(lang);
    let all = pack.all_ids(p.items.keys().copied());
    let got = p.unlocked_among(&all);
    let (name, _, _) = ui::label(w, &pack, &p, 20, true);
    save(&ui::toast(w, &name, icon(20), got, all.len(), 1.0), "toast.png");
    let (name, _, _) = ui::label(w, &pack, &p, 999, true);
    save(&ui::toast(w, &name, None, got, all.len(), 1.0), "toast-no-icon.png");
    let state = |filter, page, device| ListState {
        filter,
        page,
        reveal_hidden: false,
        key: "F11".into(),
        device,
        settings: achievements::settings::view(&Config::default(), lang, 2, ""),
        hundred: ui::HundredView {
            percent: Some(56.43),
            save: "Autosave".into(),
            when: i18n::date(lang, 1_765_400_000),
            goals: achievements::saves::checklist(&p, lang),
        },
        // long after opening: everything at rest
        motion: ui::Motion { clock: 10.0, ..Default::default() },
    };
    for (file, filter, page) in [("list.png", Filter::All, 0), ("list-page3.png", Filter::All, 2), ("list-unlocked.png", Filter::Unlocked, 0)] {
        save(&ui::list(lang, &pack, &p, &icon, &state(filter, page, Device::Keys), 1.0), file);
    }
    for (file, device) in [("list-pad.png", Device::Xbox), ("list-ps.png", Device::PlayStation)] {
        save(&ui::list(lang, &pack, &p, &icon, &state(Filter::All, 0, device), 1.0), file);
    }
    // every theme: toast (the Xbox one also half unfolded), list, settings
    for theme in Theme::ALL {
        let t = theme.tag();
        let (name, _, _) = ui::label(w, &pack, &p, 20, true);
        save(&skin::toast(theme, lang, 20, &name, icon(20), got, all.len(), 1.0, 1.0), &format!("{t}-toast.png"));
        save(&skin::toast(theme, lang, 20, &name, None, got, all.len(), 1.0, 1.0), &format!("{t}-toast-no-icon.png"));
        if theme == Theme::Xbox {
            for k in [0.2, 0.5] {
                save(&skin::toast(theme, lang, 20, &name, icon(20), got, all.len(), 1.0, k), &format!("{t}-toast-{k}.png"));
            }
        }
        let device = if theme == Theme::PlayStation { Device::PlayStation } else { Device::Xbox };
        save(&skin::list(theme, lang, &pack, &p, &icon, &state(Filter::All, 0, device), 1.0), &format!("{t}-list.png"));
        let mut st = state(Filter::Settings, 0, Device::Keys);
        st.settings.note = achievements::i18n::settings_words(lang).reset_ask.into();
        save(&skin::list(theme, lang, &pack, &p, &icon, &st, 1.0), &format!("{t}-settings.png"));
        save(&skin::list(theme, lang, &pack, &p, &icon, &state(Filter::Hundred, 0, device), 1.0), &format!("{t}-100.png"));
        // the list as it opens, and right after a tab change
        for k in [0.08, 0.2] {
            let mut st = state(Filter::All, 0, device);
            st.motion.clock = k;
            save(&skin::list(theme, lang, &pack, &p, &icon, &st, 1.0), &format!("{t}-open-{k}.png"));
            let mut st = state(Filter::Unlocked, 0, device);
            st.motion = ui::Motion { clock: 5.0 + k, changed_at: 5.0, from_filter: Some(Filter::All), from_page: 0, from_sel: 0 };
            save(&skin::list(theme, lang, &pack, &p, &icon, &st, 1.0), &format!("{t}-tab-{k}.png"));
        }
        // the toast a while after it came in (for themes whose toast keeps moving)
        save(&skin::toast(theme, lang, 20, &name, icon(20), got, all.len(), 1.0, 3.0), &format!("{t}-toast-later.png"));
    }
    let st = state(Filter::All, 0, Device::Keys);
    save(&ui::list(lang, &achievements::pack::load(None, lang), &p, &|_| None, &st, 1.0), "list-no-pack.png");

    // the emblem alone, on transparency
    let mut logo = Canvas::new(256, 256);
    ui::emblem(&mut logo, 128.0, 128.0, 120.0, true);
    let f = std::fs::File::create(out.join("logo.png")).unwrap();
    let mut e = png::Encoder::new(std::io::BufWriter::new(f), 256, 256);
    e.set_color(png::ColorType::Rgba);
    e.set_depth(png::BitDepth::Eight);
    e.write_header().unwrap().write_image_data(&logo.rgba()).unwrap();
}
