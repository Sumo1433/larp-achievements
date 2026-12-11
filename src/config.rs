//! `config.ini` in the data folder. Written with the defaults on first start, so the player
//! sees what can be changed, and again whenever a setting changes in the game.

#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// `auto` or a language tag (`ru`, `uk`, `en`...).
    pub language: String,
    /// Show names of hidden achievements before they are unlocked.
    pub reveal_hidden: bool,
    pub sound: bool,
    /// Size of the toast and the list, 0.6 to 2.0 times the default.
    pub scale: f32,
    /// Seconds the toast stays on screen.
    pub toast_seconds: f32,
    /// Virtual key that opens and closes the list: F1 to F12.
    pub key: u8,
    pub theme: Theme,
    /// Where the toast shows; `Auto` is the theme's own place.
    pub place: Place,
    /// Loudness of the toast's sound, 0 to 100.
    pub volume: u8,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            language: "auto".into(),
            reveal_hidden: false,
            sound: true,
            scale: 1.0,
            toast_seconds: 5.5,
            key: 0x7A,
            theme: Theme::Own,
            place: Place::Auto,
            volume: 80,
        }
    }
}

/// The look of the toast and the list.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Theme {
    #[default]
    Own,
    Xbox,
    PlayStation,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::Own, Theme::Xbox, Theme::PlayStation];
    pub fn tag(self) -> &'static str {
        match self {
            Theme::Own => "own",
            Theme::Xbox => "xbox",
            Theme::PlayStation => "playstation",
        }
    }
    /// Where this theme puts the toast unless the player chose a place.
    pub fn place(self) -> Place {
        if self == Theme::PlayStation {
            Place::TopRight
        } else {
            Place::Bottom
        }
    }
}

/// A place on the screen for the toast.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Place {
    #[default]
    Auto,
    TopLeft,
    Top,
    TopRight,
    BottomLeft,
    Bottom,
    BottomRight,
}

impl Place {
    pub const ALL: [Place; 7] = [Place::Auto, Place::TopLeft, Place::Top, Place::TopRight, Place::BottomLeft, Place::Bottom, Place::BottomRight];
    pub fn tag(self) -> &'static str {
        match self {
            Place::Auto => "auto",
            Place::TopLeft => "top-left",
            Place::Top => "top",
            Place::TopRight => "top-right",
            Place::BottomLeft => "bottom-left",
            Place::Bottom => "bottom",
            Place::BottomRight => "bottom-right",
        }
    }
    /// (column, row): column 0 left, 1 centre, 2 right; row 0 top, 1 bottom. `Auto` follows `theme`.
    pub fn grid(self, theme: Theme) -> (u8, u8) {
        match self {
            Place::Auto => theme.place().grid(theme),
            Place::TopLeft => (0, 0),
            Place::Top => (1, 0),
            Place::TopRight => (2, 0),
            Place::BottomLeft => (0, 1),
            Place::Bottom => (1, 1),
            Place::BottomRight => (2, 1),
        }
    }
}

fn pick<T: Copy>(all: &[T], tag: impl Fn(T) -> &'static str, v: &str) -> Option<T> {
    all.iter().copied().find(|x| tag(*x).eq_ignore_ascii_case(v.trim()))
}

/// The file's text for `c`: every setting, each under a line saying what it takes.
pub fn to_text(c: &Config) -> String {
    let langs: Vec<&str> = crate::i18n::ALL.iter().map(|l| l.tag()).collect();
    let places: Vec<&str> = Place::ALL.iter().map(|p| p.tag()).collect();
    format!(
        "; Achievements for larp. Also changed in the game: open the list, then Settings.\n\
         ; language: auto (Windows' language, else English) or {langs}\n\
         language = {}\n\
         ; theme: own, xbox or playstation\n\
         theme = {}\n\
         ; place: where the toast shows: {places} (auto: the theme's place)\n\
         place = {}\n\
         ; hidden: hide (names of hidden achievements stay secret until unlocked) or show\n\
         hidden = {}\n\
         ; sound: on or off\n\
         sound = {}\n\
         ; volume: loudness of the sound, 0 to 100\n\
         volume = {}\n\
         ; scale: size of the toast and the list, 0.6 to 2.0\n\
         scale = {}\n\
         ; toast_seconds: how long the toast stays, 2 to 15\n\
         toast_seconds = {}\n\
         ; key: opens and closes the list, F1 to F12 (larp takes F6, F7, F8, F9, F10)\n\
         key = {}\n",
        c.language,
        c.theme.tag(),
        c.place.tag(),
        if c.reveal_hidden { "show" } else { "hide" },
        if c.sound { "on" } else { "off" },
        c.volume,
        c.scale,
        c.toast_seconds,
        key_name(c.key),
        langs = langs.join(", "),
        places = places.join(", "),
    )
}

fn on(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "1" | "on" | "yes" | "true" | "show" => Some(true),
        "0" | "off" | "no" | "false" | "hide" => Some(false),
        _ => None,
    }
}

pub fn parse(text: &str) -> Config {
    let mut c = Config::default();
    for line in text.lines() {
        let line = line.split([';', '#']).next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else { continue };
        let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
        match k.as_str() {
            "language" if !v.is_empty() => c.language = v.to_string(),
            "hidden" => c.reveal_hidden = on(v).unwrap_or(c.reveal_hidden),
            "sound" => c.sound = on(v).unwrap_or(c.sound),
            "scale" => c.scale = v.parse::<f32>().ok().filter(|x| x.is_finite()).map_or(c.scale, |x| x.clamp(0.6, 2.0)),
            "toast_seconds" => {
                c.toast_seconds = v.parse::<f32>().ok().filter(|x| x.is_finite()).map_or(c.toast_seconds, |x| x.clamp(2.0, 15.0))
            }
            "key" => c.key = key_code(v).unwrap_or(c.key),
            "theme" => c.theme = pick(&Theme::ALL, Theme::tag, v).unwrap_or(c.theme),
            "place" => c.place = pick(&Place::ALL, Place::tag, v).unwrap_or(c.place),
            "volume" => c.volume = v.parse::<u32>().map_or(c.volume, |x| x.min(100) as u8),
            _ => {}
        }
    }
    c
}

/// `F1`..`F12` to its virtual key.
pub fn key_code(name: &str) -> Option<u8> {
    let n: u8 = name.trim().strip_prefix(['F', 'f'])?.parse().ok()?;
    (1..=12).contains(&n).then(|| 0x6F + n)
}

/// The name shown for a key from `key_code`.
pub fn key_name(vk: u8) -> String {
    format!("F{}", vk - 0x6F)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips() {
        assert_eq!(parse(&to_text(&Config::default())), Config::default());
        let c = Config {
            language: "uk".into(),
            reveal_hidden: true,
            sound: false,
            scale: 1.4,
            toast_seconds: 8.0,
            key: 0x70,
            theme: Theme::PlayStation,
            place: Place::TopLeft,
            volume: 35,
        };
        assert_eq!(parse(&to_text(&c)), c);
    }

    #[test]
    fn values() {
        let c = parse("language = uk\nhidden=show ; comment\nsound = off\nscale = 9\ntoast_seconds = nope\n[x]\n");
        assert_eq!(c.language, "uk");
        assert!(c.reveal_hidden && !c.sound);
        assert_eq!(c.scale, 2.0);
        assert_eq!(c.toast_seconds, 5.5);
        assert_eq!(c.key, 0x7A);
        assert_eq!(parse("key = f7").key, 0x76);
        assert_eq!(parse("key = F13").key, 0x7A);
        assert_eq!(key_name(0x70), "F1");
        let c = parse("theme = PlayStation\nplace = nowhere\nvolume = 400");
        assert_eq!((c.theme, c.place, c.volume), (Theme::PlayStation, Place::Auto, 100));
        assert_eq!(Place::Auto.grid(Theme::PlayStation), (2, 0));
    }
}
