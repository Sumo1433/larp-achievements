//! The mod's own words in each language, and which language to use.
//!
//! The language is `language` in the mod's `config.ini`, or with `auto` the system's display
//! languages, which the game itself follows under larp, or English.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Ru,
    Uk,
    De,
    Fr,
    Es,
    It,
    Pl,
    PtBr,
    Tr,
    ZhCn,
    ZhTw,
}

pub const ALL: [Lang; 12] =
    [Lang::En, Lang::Ru, Lang::Uk, Lang::De, Lang::Fr, Lang::Es, Lang::It, Lang::Pl, Lang::PtBr, Lang::Tr, Lang::ZhCn, Lang::ZhTw];

impl Lang {
    /// The tag the content pack's files are named by (`names.<tag>.tsv`).
    pub fn tag(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ru => "ru",
            Lang::Uk => "uk",
            Lang::De => "de",
            Lang::Fr => "fr",
            Lang::Es => "es",
            Lang::It => "it",
            Lang::Pl => "pl",
            Lang::PtBr => "pt-BR",
            Lang::Tr => "tr",
            Lang::ZhCn => "zh-CN",
            Lang::ZhTw => "zh-TW",
        }
    }

    /// A tag as Windows or larp writes it (`ru-RU`, `pt_BR`, `zh-Hant-TW`, `uk`), if it is one
    /// of ours.
    pub fn from_tag(tag: &str) -> Option<Lang> {
        let t = tag.trim().replace('_', "-").to_ascii_lowercase();
        if t.is_empty() {
            return None;
        }
        let primary = t.split('-').next().unwrap_or("");
        Some(match primary {
            "en" => Lang::En,
            "ru" => Lang::Ru,
            "uk" | "ua" => Lang::Uk,
            "de" => Lang::De,
            "fr" => Lang::Fr,
            "es" => Lang::Es,
            "it" => Lang::It,
            "pl" => Lang::Pl,
            "pt" => Lang::PtBr,
            "tr" => Lang::Tr,
            "zh" => {
                if t.contains("hant") || t.contains("-tw") || t.contains("-hk") || t.contains("-mo") {
                    Lang::ZhTw
                } else {
                    Lang::ZhCn
                }
            }
            _ => return None,
        })
    }
}

/// An explicit choice: a tag we know, not `auto`/`system`/empty.
fn explicit(v: Option<&str>) -> Option<Lang> {
    let v = v?.trim();
    if v.is_empty() || v.eq_ignore_ascii_case("auto") || v.eq_ignore_ascii_case("system") {
        return None;
    }
    Lang::from_tag(v)
}

/// Picks the language: the mod's setting, then Windows' languages in preference order (the
/// game follows Windows too), then English.
pub fn choose(mod_setting: Option<&str>, system: &[String]) -> Lang {
    explicit(mod_setting)
        .or_else(|| system.iter().find_map(|t| Lang::from_tag(t)))
        .unwrap_or(Lang::En)
}

/// Every piece of text the mod shows.
pub struct Words {
    pub title: &'static str,
    pub unlocked_toast: &'static str,
    /// "{n} of {m}"
    pub n_of_m: &'static str,
    pub all: &'static str,
    pub unlocked: &'static str,
    pub locked: &'static str,
    pub hidden_name: &'static str,
    pub hidden_desc: &'static str,
    /// "Achievement {n}" when the content pack has no name for it
    pub numbered: &'static str,
    pub empty: &'static str,
    pub hint_close: &'static str,
    pub hint_pages: &'static str,
    pub hint_filter: &'static str,
    /// "Page {n} / {m}"
    pub page: &'static str,
    pub no_pack: &'static str,
}

pub fn words(l: Lang) -> &'static Words {
    match l {
        Lang::En => &EN,
        Lang::Ru => &RU,
        Lang::Uk => &UK,
        Lang::De => &DE,
        Lang::Fr => &FR,
        Lang::Es => &ES,
        Lang::It => &IT,
        Lang::Pl => &PL,
        Lang::PtBr => &PT,
        Lang::Tr => &TR,
        Lang::ZhCn => &ZH_CN,
        Lang::ZhTw => &ZH_TW,
    }
}

/// `pattern` with `{n}` and `{m}` filled in.
pub fn fill(pattern: &str, n: impl ToString, m: impl ToString) -> String {
    pattern.replace("{n}", &n.to_string()).replace("{m}", &m.to_string())
}

/// A unix time as a calendar date, in the order the language writes dates.
pub fn date(l: Lang, unix: u64) -> String {
    let (y, m, d) = civil(unix / 86400);
    match l {
        Lang::En | Lang::ZhCn | Lang::ZhTw => format!("{y}-{m:02}-{d:02}"),
        Lang::Fr | Lang::Es | Lang::It | Lang::PtBr => format!("{d:02}/{m:02}/{y}"),
        _ => format!("{d:02}.{m:02}.{y}"),
    }
}

/// Days since 1970-01-01 as (year, month, day), proleptic Gregorian.
fn civil(days: u64) -> (i64, u32, u32) {
    let z = days as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    (y, m, d)
}

static EN: Words = Words {
    title: "Achievements",
    unlocked_toast: "Achievement unlocked",
    n_of_m: "{n} of {m}",
    all: "All",
    unlocked: "Unlocked",
    locked: "Locked",
    hidden_name: "Hidden achievement",
    hidden_desc: "Keep playing to reveal it",
    numbered: "Achievement {n}",
    empty: "Nothing here yet",
    hint_close: "close",
    hint_pages: "pages",
    hint_filter: "filter",
    page: "Page {n} / {m}",
    no_pack: "no names: put the pack in mods\\achievements",
};
static RU: Words = Words {
    title: "Достижения",
    unlocked_toast: "Достижение получено",
    n_of_m: "{n} из {m}",
    all: "Все",
    unlocked: "Получено",
    locked: "Не получено",
    hidden_name: "Скрытое достижение",
    hidden_desc: "Продолжайте играть, чтобы открыть",
    numbered: "Достижение {n}",
    empty: "Здесь пока пусто",
    hint_close: "закрыть",
    hint_pages: "листать",
    hint_filter: "фильтр",
    page: "Стр. {n} / {m}",
    no_pack: "нет названий: положите пакет в mods\\achievements",
};
static UK: Words = Words {
    title: "Досягнення",
    unlocked_toast: "Досягнення отримано",
    n_of_m: "{n} з {m}",
    all: "Усі",
    unlocked: "Отримано",
    locked: "Не отримано",
    hidden_name: "Приховане досягнення",
    hidden_desc: "Грайте далі, щоб відкрити",
    numbered: "Досягнення {n}",
    empty: "Тут поки порожньо",
    hint_close: "закрити",
    hint_pages: "гортати",
    hint_filter: "фільтр",
    page: "Стор. {n} / {m}",
    no_pack: "немає назв: покладіть пакет у mods\\achievements",
};
static DE: Words = Words {
    title: "Erfolge",
    unlocked_toast: "Erfolg freigeschaltet",
    n_of_m: "{n} von {m}",
    all: "Alle",
    unlocked: "Freigeschaltet",
    locked: "Gesperrt",
    hidden_name: "Geheimer Erfolg",
    hidden_desc: "Spiel weiter, um ihn aufzudecken",
    numbered: "Erfolg {n}",
    empty: "Hier ist noch nichts",
    hint_close: "schließen",
    hint_pages: "blättern",
    hint_filter: "Filter",
    page: "Seite {n} / {m}",
    no_pack: "keine Namen: Paket nach mods\\achievements legen",
};
static FR: Words = Words {
    title: "Succès",
    unlocked_toast: "Succès débloqué",
    n_of_m: "{n} sur {m}",
    all: "Tous",
    unlocked: "Débloqués",
    locked: "Verrouillés",
    hidden_name: "Succès secret",
    hidden_desc: "Continuez à jouer pour le révéler",
    numbered: "Succès {n}",
    empty: "Rien pour l'instant",
    hint_close: "fermer",
    hint_pages: "pages",
    hint_filter: "filtre",
    page: "Page {n} / {m}",
    no_pack: "pas de noms : mettez le pack dans mods\\achievements",
};
static ES: Words = Words {
    title: "Logros",
    unlocked_toast: "Logro desbloqueado",
    n_of_m: "{n} de {m}",
    all: "Todos",
    unlocked: "Desbloqueados",
    locked: "Bloqueados",
    hidden_name: "Logro secreto",
    hidden_desc: "Sigue jugando para descubrirlo",
    numbered: "Logro {n}",
    empty: "Aún no hay nada",
    hint_close: "cerrar",
    hint_pages: "páginas",
    hint_filter: "filtro",
    page: "Pág. {n} / {m}",
    no_pack: "sin nombres: pon el paquete en mods\\achievements",
};
static IT: Words = Words {
    title: "Obiettivi",
    unlocked_toast: "Obiettivo sbloccato",
    n_of_m: "{n} su {m}",
    all: "Tutti",
    unlocked: "Sbloccati",
    locked: "Bloccati",
    hidden_name: "Obiettivo segreto",
    hidden_desc: "Continua a giocare per scoprirlo",
    numbered: "Obiettivo {n}",
    empty: "Ancora niente",
    hint_close: "chiudi",
    hint_pages: "pagine",
    hint_filter: "filtro",
    page: "Pag. {n} / {m}",
    no_pack: "nessun nome: metti il pacchetto in mods\\achievements",
};
static PL: Words = Words {
    title: "Osiągnięcia",
    unlocked_toast: "Odblokowano osiągnięcie",
    n_of_m: "{n} z {m}",
    all: "Wszystkie",
    unlocked: "Odblokowane",
    locked: "Zablokowane",
    hidden_name: "Ukryte osiągnięcie",
    hidden_desc: "Graj dalej, aby je odkryć",
    numbered: "Osiągnięcie {n}",
    empty: "Na razie pusto",
    hint_close: "zamknij",
    hint_pages: "strony",
    hint_filter: "filtr",
    page: "Str. {n} / {m}",
    no_pack: "brak nazw: umieść pakiet w mods\\achievements",
};
static PT: Words = Words {
    title: "Conquistas",
    unlocked_toast: "Conquista desbloqueada",
    n_of_m: "{n} de {m}",
    all: "Todas",
    unlocked: "Desbloqueadas",
    locked: "Bloqueadas",
    hidden_name: "Conquista secreta",
    hidden_desc: "Continue jogando para revelá-la",
    numbered: "Conquista {n}",
    empty: "Nada por aqui ainda",
    hint_close: "fechar",
    hint_pages: "páginas",
    hint_filter: "filtro",
    page: "Pág. {n} / {m}",
    no_pack: "sem nomes: coloque o pacote em mods\\achievements",
};
static TR: Words = Words {
    title: "Başarımlar",
    unlocked_toast: "Başarım açıldı",
    n_of_m: "{n} / {m}",
    all: "Tümü",
    unlocked: "Açılanlar",
    locked: "Kilitli",
    hidden_name: "Gizli başarım",
    hidden_desc: "Açmak için oynamaya devam et",
    numbered: "Başarım {n}",
    empty: "Henüz bir şey yok",
    hint_close: "kapat",
    hint_pages: "sayfa",
    hint_filter: "filtre",
    page: "Sayfa {n} / {m}",
    no_pack: "ad yok: paketi mods\\achievements içine koyun",
};
static ZH_CN: Words = Words {
    title: "成就",
    unlocked_toast: "成就已解锁",
    n_of_m: "{n} / {m}",
    all: "全部",
    unlocked: "已解锁",
    locked: "未解锁",
    hidden_name: "隐藏成就",
    hidden_desc: "继续游戏以揭晓",
    numbered: "成就 {n}",
    empty: "这里还没有内容",
    hint_close: "关闭",
    hint_pages: "翻页",
    hint_filter: "筛选",
    page: "第 {n} / {m} 页",
    no_pack: "无名称：请把名称包放到 mods\\achievements",
};
static ZH_TW: Words = Words {
    title: "成就",
    unlocked_toast: "成就已解鎖",
    n_of_m: "{n} / {m}",
    all: "全部",
    unlocked: "已解鎖",
    locked: "未解鎖",
    hidden_name: "隱藏成就",
    hidden_desc: "繼續遊戲以揭曉",
    numbered: "成就 {n}",
    empty: "這裡還沒有內容",
    hint_close: "關閉",
    hint_pages: "翻頁",
    hint_filter: "篩選",
    page: "第 {n} / {m} 頁",
    no_pack: "無名稱：請把名稱包放到 mods\\achievements",
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_from_windows_and_larp() {
        assert_eq!(Lang::from_tag("ru-RU"), Some(Lang::Ru));
        assert_eq!(Lang::from_tag("uk-UA"), Some(Lang::Uk));
        assert_eq!(Lang::from_tag("pt_BR"), Some(Lang::PtBr));
        assert_eq!(Lang::from_tag("zh-Hant-TW"), Some(Lang::ZhTw));
        assert_eq!(Lang::from_tag("zh-CN"), Some(Lang::ZhCn));
        assert_eq!(Lang::from_tag("ja-JP"), None);
        assert_eq!(Lang::from_tag(""), None);
        for l in ALL {
            assert_eq!(Lang::from_tag(l.tag()), Some(l));
        }
    }

    #[test]
    fn choice_order() {
        let sys = vec!["ja-JP".to_string(), "uk-UA".to_string(), "en-US".to_string()];
        assert_eq!(choose(None, &sys), Lang::Uk);
        assert_eq!(choose(Some("auto"), &sys), Lang::Uk);
        assert_eq!(choose(Some("en"), &sys), Lang::En);
        assert_eq!(choose(Some("xx"), &[]), Lang::En);
    }

    #[test]
    fn dates() {
        assert_eq!(date(Lang::Ru, 0), "01.01.1970");
        assert_eq!(date(Lang::En, 1_765_152_000), "2025-12-08");
        assert_eq!(date(Lang::Fr, 951_782_400), "29/02/2000");
    }

    #[test]
    fn every_language_fills_its_patterns() {
        for l in ALL {
            let w = words(l);
            assert!(fill(w.n_of_m, 3, 54).contains("54"));
            assert!(fill(w.page, 1, 4).contains('4'));
            assert!(fill(w.numbered, 12, 0).contains("12"));
        }
    }
}
