//! In the game: paths, settings, the hook, larp's own record, and the windows over the game.
use crate::config::{self, Config};
use crate::gfx::{Canvas, Image};
use crate::i18n::{self, Lang};
use crate::pack::{self, Pack};
use crate::progress::{self, Progress};
use crate::ui::{self, Filter, ListState};
use crate::win::*;
use std::collections::{HashMap, VecDeque};
use std::ffi::c_void;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
static TX: OnceLock<Mutex<Sender<(u32, u32)>>> = OnceLock::new();

pub fn log(line: &str) {
    if let Ok(mut g) = LOG.lock() {
        if let Some(f) = g.as_mut() {
            let _ = writeln!(f, "[{}] {line}", now());
        }
    }
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

fn local() -> PathBuf {
    PathBuf::from(std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into()))
}

/// A path variable read the way larp reads `LARP_DATA_DIR`: spaces, then quotes, then spaces trimmed;
/// empty means unset; a relative path is kept as it is.
fn env_path(v: Option<&str>) -> Option<PathBuf> {
    let v = v?.trim().trim_matches('"').trim();
    (!v.is_empty()).then(|| PathBuf::from(v))
}

/// Where the data lives and why: `ACH_DIR` (tests), else beside larp's own saves in `LARP_DATA_DIR`,
/// else `%LOCALAPPDATA%\larp\achievements` (where larp itself falls back to when it is unset).
fn pick_dir(ach: Option<&str>, larp_data: Option<&str>, local: &Path) -> (PathBuf, &'static str) {
    if let Some(d) = ach {
        return (PathBuf::from(d), "ACH_DIR");
    }
    match env_path(larp_data) {
        Some(d) => (d.join("achievements"), "LARP_DATA_DIR"),
        None => (local.join("larp").join("achievements"), "LARP_DATA_DIR not set"),
    }
}

pub fn data_dir() -> PathBuf {
    let var = |k| std::env::var(k).ok();
    pick_dir(var("ACH_DIR").as_deref(), var("LARP_DATA_DIR").as_deref(), &local()).0
}

/// Moves data over once into a folder that has no progress yet, from the first older folder that has:
/// 2.0's `%LOCALAPPDATA%\larp\achievements`, then v1's `%LOCALAPPDATA%\victory\Achievements`.
/// Copies `progress.txt`, `config.ini` and own icons; the old folder stays as it was.
fn migrate(dir: &Path, local: &Path) -> Option<PathBuf> {
    if dir.join("progress.txt").exists() {
        return None;
    }
    let olds = [local.join("larp").join("achievements"), local.join("victory").join("Achievements")];
    let old = olds.into_iter().find(|o| o != dir && o.join("progress.txt").exists())?;
    let _ = std::fs::create_dir_all(dir.join("icons"));
    for f in ["config.ini", "progress.txt"] {
        if old.join(f).exists() && !dir.join(f).exists() {
            let _ = std::fs::copy(old.join(f), dir.join(f));
        }
    }
    for e in std::fs::read_dir(old.join("icons")).into_iter().flatten().flatten() {
        let _ = std::fs::copy(e.path(), dir.join("icons").join(e.file_name()));
    }
    Some(old)
}

fn read_text(p: &Path) -> Option<String> {
    let b = std::fs::read(p).ok()?;
    if b.starts_with(&[0xff, 0xfe]) {
        let u: Vec<u16> = b[2..].as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)).collect();
        return String::from_utf16(&u).ok();
    }
    Some(String::from_utf8_lossy(&b).into_owned())
}

fn language(cfg: &Config) -> Lang {
    i18n::choose(Some(&cfg.language), &ui_languages())
}

// ---- windows over the game ----

static mut OURS: [usize; 2] = [0; 2];

unsafe extern "system" fn wndproc(h: HANDLE, m: u32, w: usize, l: isize) -> isize {
    DefWindowProcW(h, m, w, l)
}

unsafe extern "system" fn pick(h: HANDLE, best: isize) -> i32 {
    let best = &mut *(best as *mut (HANDLE, i64));
    let mut pid = 0;
    GetWindowThreadProcessId(h, &mut pid);
    if pid != GetCurrentProcessId() || IsWindowVisible(h) == 0 || (*std::ptr::addr_of!(OURS)).contains(&(h as usize)) {
        return 1;
    }
    let mut r = RECT::default();
    GetClientRect(h, &mut r);
    let area = (r.right - r.left) as i64 * (r.bottom - r.top) as i64;
    if area > best.1 {
        *best = (h, area);
    }
    1
}

fn game_window() -> HANDLE {
    let mut best: (HANDLE, i64) = (std::ptr::null_mut(), 0);
    unsafe { EnumWindows(pick, &mut best as *mut _ as isize) };
    best.0
}

/// The game window's client area in screen pixels.
fn client(h: HANDLE) -> Option<RECT> {
    unsafe {
        if h.is_null() || IsIconic(h) != 0 {
            return None;
        }
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        let mut p = POINT::default();
        ClientToScreen(h, &mut p);
        (r.bottom > 100).then(|| RECT { left: p.x, top: p.y, right: p.x + r.right, bottom: p.y + r.bottom })
    }
}

/// Shows `c` in the layered window `win` at (x, y) with opacity `alpha`.
fn present(win: HANDLE, c: &[u32], cw: usize, ch: usize, x: i32, y: i32, alpha: u8) {
    unsafe {
        let bi = BITMAPINFOHEADER { size: 40, width: cw as i32, height: -(ch as i32), planes: 1, bit_count: 32, compression: 0,
            size_image: 0, xppm: 0, yppm: 0, clr_used: 0, clr_important: 0 };
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let mut bits: *mut c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(dc, &bi, 0, &mut bits, std::ptr::null_mut(), 0);
        if !bmp.is_null() && !bits.is_null() {
            std::ptr::copy_nonoverlapping(c.as_ptr(), bits as *mut u32, cw * ch);
            let old = SelectObject(dc, bmp);
            let blend = BLENDFUNCTION { op: 0, flags: 0, alpha, format: 1 };
            let pos = POINT { x, y };
            let size = SIZE { cx: cw as i32, cy: ch as i32 };
            let src = POINT::default();
            UpdateLayeredWindow(win, std::ptr::null_mut(), &pos, &size, dc, &src, 0, &blend, 2);
            // topmost, no move/size/activate, show
            SetWindowPos(win, -1isize as HANDLE, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40);
            SelectObject(dc, old);
            DeleteObject(bmp);
        }
        DeleteDC(dc);
    }
}

fn new_window(class: &[u16]) -> HANDLE {
    // layered | transparent (clicks pass through) | topmost | tool window | no activate
    unsafe {
        CreateWindowExW(0x80000 | 0x20 | 0x8 | 0x80 | 0x0800_0000, class.as_ptr(), class.as_ptr(), 0x8000_0000, 0, 0, 1, 1,
            std::ptr::null_mut(), std::ptr::null_mut(), GetModuleHandleW(std::ptr::null()), std::ptr::null_mut())
    }
}

/// The mod's own unlock sound: two rising bell-like notes, synthesised, as an in-memory WAV.
fn chime() -> Vec<u16> {
    let rate = 44100u32;
    let n = (rate as f32 * 1.2) as usize;
    let mut pcm = Vec::with_capacity(n * 2);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let note = |start: f32, f: f32| {
            if t < start {
                return 0.0;
            }
            let u = t - start;
            let env = (u / 0.005).min(1.0) * (-u / 0.32).exp();
            let tau = std::f32::consts::TAU;
            env * ((tau * f * u).sin() + 0.35 * (tau * 2.0 * f * u).sin() + 0.12 * (tau * 3.01 * f * u).sin())
        };
        let v = 0.2 * (note(0.0, 880.0) + note(0.12, 1318.5) + 0.6 * note(0.24, 1760.0));
        pcm.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    for v in [1u16, 1u16] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 2).to_le_bytes());
    for v in [2u16, 16u16] {
        w.extend_from_slice(&v.to_le_bytes());
    }
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(&pcm);
    w.chunks(2).map(|c| u16::from_le_bytes([c[0], *c.get(1).unwrap_or(&0)])).collect()
}

struct Pad(Option<unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32>);

impl Pad {
    fn new() -> Pad {
        unsafe {
            let m = LoadLibraryW(wide("xinput1_4.dll").as_ptr());
            let f = if m.is_null() { std::ptr::null_mut() } else { GetProcAddress(m, c"XInputGetState".as_ptr().cast()) };
            Pad((!f.is_null()).then(|| std::mem::transmute(f)))
        }
    }
    fn buttons(&self) -> u16 {
        let Some(get) = self.0 else { return 0 };
        let mut all = 0;
        for i in 0..4 {
            let mut s = XINPUT_STATE::default();
            if unsafe { get(i, &mut s) } == 0 {
                all |= s.buttons;
            }
        }
        all
    }
}

const PAD_UP: u16 = 0x1;
const PAD_DOWN: u16 = 0x2;
const PAD_LEFT: u16 = 0x4;
const PAD_RIGHT: u16 = 0x8;
const PAD_LB: u16 = 0x100;
const PAD_RB: u16 = 0x200;
const TOAST_IN: f32 = 0.3;
const TOAST_OUT: f32 = 0.45;

struct Icons {
    own: PathBuf,
    cache: HashMap<u32, Option<Image>>,
}

impl Icons {
    fn get(&mut self, pack: &Pack, id: u32) -> Option<&Image> {
        if !self.cache.contains_key(&id) {
            let img = pack.icon_path(&self.own, id).and_then(|p| crate::icons::load(&p));
            self.cache.insert(id, img);
        }
        self.cache.get(&id).and_then(Option::as_ref)
    }
}

fn ui(rx: Receiver<(u32, u32)>, dir: PathBuf) {
    let class = wide("LarpAchievements");
    let wc = WNDCLASSW { style: 0, wndproc, cls_extra: 0, wnd_extra: 0, instance: unsafe { GetModuleHandleW(std::ptr::null()) },
        icon: std::ptr::null_mut(), cursor: std::ptr::null_mut(), background: std::ptr::null_mut(), menu_name: std::ptr::null(),
        class_name: class.as_ptr() };
    unsafe { RegisterClassW(&wc) };
    let toast_win = new_window(&class);
    let list_win = new_window(&class);
    unsafe { OURS = [toast_win as usize, list_win as usize] };

    // settings
    let cfg_path = dir.join("config.ini");
    if !cfg_path.exists() {
        let _ = std::fs::write(&cfg_path, config::DEFAULT_TEXT);
    }
    let cfg = read_text(&cfg_path).map(|t| config::parse(&t)).unwrap_or_default();
    let lang = language(&cfg);
    let pack_dirs: Vec<PathBuf> =
        own_dir().map(|d| vec![d.join("achievements"), dir.join("pack")]).unwrap_or_else(|| vec![dir.join("pack")]);
    let pack_dir = pack::find(&pack_dirs);
    let pack = pack::load(pack_dir.as_deref(), lang);
    log(&format!(
        "language {}, pack {}",
        lang.tag(),
        pack_dir.as_ref().map_or("none".to_string(), |d| format!("{} ({} achievements)", d.display(), pack.ids.len()))
    ));
    let mut icons = Icons { own: dir.join("icons"), cache: HashMap::new() };

    // progress
    let path = dir.join("progress.txt");
    let first_run = !path.exists();
    let mut progress = read_text(&path).map(|t| Progress::from_text(&t)).unwrap_or_default();
    log(&format!("{} unlocked so far{}", progress.unlocked_among(&[]), if first_run { " (first run: importing quietly)" } else { "" }));
    let mut quiet_until: Option<Instant> = None;
    let sound = chime();

    let pad = Pad::new();
    let mut game: HANDLE = std::ptr::null_mut();
    let mut last_find = Instant::now() - Duration::from_secs(10);
    let mut queue: VecDeque<u32> = VecDeque::new();
    let mut toast: Option<(Vec<u32>, usize, usize, Instant, f32)> = None;
    let mut st = ListState { filter: Filter::All, page: 0, reveal_hidden: cfg.reveal_hidden, key: crate::config::key_name(cfg.key), pad: false };
    let mut list_open = false;
    let mut dirty = false;
    let mut prev_keys = [false; 4];
    let mut prev_pad = 0u16;

    loop {
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, 1) != 0 {
                TranslateMessage(&m);
                DispatchMessageW(&m);
            }
        }
        if game.is_null() || last_find.elapsed() > Duration::from_secs(3) {
            game = game_window();
            last_find = Instant::now();
        }

        let mut changed = false;
        // what the game reported
        while let Ok((id, pct)) = rx.try_recv() {
            if first_run && quiet_until.is_none() {
                quiet_until = Some(Instant::now() + Duration::from_secs(90));
            }
            let before = progress.get(id);
            let newly = progress.apply(id, pct, now());
            changed |= progress.get(id) != before;
            let quiet = quiet_until.is_some_and(|t| Instant::now() < t);
            if newly {
                log(&format!("unlocked {id}{}", if quiet { " (import)" } else { "" }));
                if !quiet {
                    queue.push_back(id);
                }
            }
        }
        if changed {
            if let Err(e) = progress::save(&path, &progress) {
                log(&format!("could not save progress: {e}"));
            }
            dirty = true;
        }

        let rect = client(game);
        let focused = !game.is_null() && unsafe { GetForegroundWindow() } == game;

        // input: the config key (F11; larp has F6-F10) or LB+RB+down toggles (L3+R3 is the game's, LB+RB+View larp's menu);
        // PgUp/PgDn or d-pad left/right turn pages; Tab or LB+RB+up changes the filter
        let key = |vk: i32| unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000 != 0;
        let keys = [focused && key(cfg.key as i32), focused && key(0x21), focused && key(0x22), focused && key(0x09)];
        let pressed = |i: usize| keys[i] && !prev_keys[i];
        let b = if focused { pad.buttons() } else { 0 };
        let down = |mask: u16| b & mask == mask && prev_pad & mask != mask;
        if pressed(0) || down(PAD_DOWN | PAD_LB | PAD_RB) {
            list_open = !list_open;
            dirty = true;
        }
        if list_open {
            let count = ui::visible(&progress, &pack, st.filter).len();
            if (pressed(1) || down(PAD_LEFT)) && st.page > 0 {
                st.page -= 1;
                dirty = true;
            }
            if (pressed(2) || down(PAD_RIGHT)) && st.page + 1 < ui::pages(count) {
                st.page += 1;
                dirty = true;
            }
            if pressed(3) || down(PAD_UP | PAD_LB | PAD_RB) {
                st.filter = st.filter.next();
                st.page = 0;
                dirty = true;
            }
        }
        // the footer follows the device used last
        let pad_now = if b & !prev_pad != 0 { true } else if (0..4).any(pressed) { false } else { st.pad };
        if pad_now != st.pad {
            st.pad = pad_now;
            dirty |= list_open;
        }
        prev_keys = keys;
        prev_pad = b;

        // list
        match (list_open && focused, rect) {
            (true, Some(r)) if dirty => {
                let chh = (r.bottom - r.top) as f32;
                let s = ((chh / 1080.0) * cfg.scale).clamp(0.6, 2.0).min(chh * 0.96 / 840.0);
                // icons first: the drawing borrows them
                for id in pack.all_ids(progress.items.keys().copied()) {
                    icons.get(&pack, id);
                }
                let cache = &icons.cache;
                let c: Canvas = ui::list(lang, &pack, &progress, &|id| cache.get(&id).and_then(Option::as_ref), &st, s);
                let x = r.left + (r.right - r.left - c.w as i32) / 2;
                let y = r.top + (r.bottom - r.top - c.h as i32) / 2;
                present(list_win, &c.bgra(), c.w, c.h, x, y, 255);
                dirty = false;
            }
            (true, Some(_)) => {}
            _ => {
                if list_open && !focused {
                    list_open = false;
                }
                unsafe { ShowWindow(list_win, 0) };
                dirty = true;
            }
        }

        // toast
        if toast.is_none() {
            if let (Some(id), Some(r)) = (queue.front().copied(), rect) {
                queue.pop_front();
                let s = (((r.bottom - r.top) as f32 / 1080.0) * cfg.scale).clamp(0.6, 2.0);
                let w = i18n::words(lang);
                let (name, _, _) = ui::label(w, &pack, &progress, id, true);
                let all = pack.all_ids(progress.items.keys().copied());
                let got = progress.unlocked_among(&all);
                let icon = icons.get(&pack, id);
                let c = ui::toast(w, &name, icon, got, all.len(), s);
                toast = Some((c.bgra(), c.w, c.h, Instant::now(), s));
                if cfg.sound {
                    unsafe { PlaySoundW(sound.as_ptr(), std::ptr::null_mut(), 0x4 | 0x1 | 0x2) };
                }
            }
        }
        if let Some((px, w, h, t0, s)) = &toast {
            let t = t0.elapsed().as_secs_f32();
            let hold = cfg.toast_seconds;
            let a = if t < TOAST_IN {
                t / TOAST_IN
            } else if t < TOAST_IN + hold {
                1.0
            } else {
                1.0 - (t - TOAST_IN - hold) / TOAST_OUT
            };
            match rect {
                Some(r) if a > 0.0 => {
                    // ease out while rising in
                    let e = 1.0 - (1.0 - a.min(1.0)).powi(3);
                    let rise = ((1.0 - e) * 26.0 * s) as i32;
                    let x = r.left + (r.right - r.left - *w as i32) / 2;
                    let y = r.bottom - *h as i32 - ((r.bottom - r.top) as f32 * 0.06) as i32 + rise;
                    present(toast_win, px, *w, *h, x, y, (a.clamp(0.0, 1.0) * 255.0) as u8);
                }
                _ => {
                    unsafe { ShowWindow(toast_win, 0) };
                    toast = None;
                }
            }
        }

        std::thread::sleep(Duration::from_millis(if toast.is_some() { 16 } else { 40 }));
    }
}

/// Feeds a report as if the game had sent it (for trying the mod outside the game).
pub fn inject(id: u32, pct: u32) {
    if let Some(tx) = TX.get() {
        let _ = tx.lock().map(|t| t.send((id, pct)));
    }
}

/// Starts the mod: the hook in one thread, the windows in another.
pub fn start(hook: bool) {
    let var = |k| std::env::var(k).ok();
    let (dir, why) = pick_dir(var("ACH_DIR").as_deref(), var("LARP_DATA_DIR").as_deref(), &local());
    let _ = std::fs::create_dir_all(dir.join("icons"));
    *LOG.lock().unwrap() = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("achievements.log")).ok();
    log(&format!("Achievements {} by SumoNoir", env!("CARGO_PKG_VERSION")));
    log(&format!("data folder: {} ({why})", dir.display()));
    if let Some(old) = migrate(&dir, &local()) {
        log(&format!("moved progress, settings and own icons over from {}", old.display()));
    }
    let (tx, rx) = channel();
    let _ = TX.set(Mutex::new(tx.clone()));
    if hook {
        std::thread::spawn(move || crate::hook::install(tx, &log));
    }
    std::thread::spawn(move || ui(rx, dir));
}

#[no_mangle]
extern "system" fn DllMain(_h: *mut c_void, reason: u32, _r: *mut c_void) -> i32 {
    if reason == 1 {
        start(true);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_larp_data_dir_like_larp() {
        assert_eq!(env_path(None), None);
        for empty in ["", "   ", "\"\"", "\"  \"", " \" \" "] {
            assert_eq!(env_path(Some(empty)), None, "{empty:?}");
        }
        assert_eq!(env_path(Some(r#" "D:\Larp\data" "#)), Some(PathBuf::from(r"D:\Larp\data")));
        assert_eq!(env_path(Some(r"..\data")), Some(PathBuf::from(r"..\data")));
    }

    #[test]
    fn picks_the_folder() {
        let local = Path::new(r"C:\Users\u\AppData\Local");
        assert_eq!(pick_dir(Some(r"C:\t"), Some(r"D:\Larp\data"), local), (PathBuf::from(r"C:\t"), "ACH_DIR"));
        assert_eq!(pick_dir(None, Some(r"D:\Larp\data"), local), (PathBuf::from(r"D:\Larp\data\achievements"), "LARP_DATA_DIR"));
        assert_eq!(pick_dir(None, Some(" \" \" "), local), (local.join(r"larp\achievements"), "LARP_DATA_DIR not set"));
        assert_eq!(pick_dir(None, None, local), (local.join(r"larp\achievements"), "LARP_DATA_DIR not set"));
    }

    #[test]
    fn moves_data_over_once() {
        let root = std::env::temp_dir().join(format!("ach-migrate-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let (app, v1, new) = (root.join(r"larp\achievements"), root.join(r"victory\Achievements"), root.join(r"Larp\data\achievements"));
        let put = |d: &Path, f: &str, t: &str| {
            std::fs::create_dir_all(d.join("icons")).unwrap();
            std::fs::write(d.join(f), t).unwrap();
        };
        // v1 only: it moves into the new folder
        put(&v1, "progress.txt", "v1");
        assert_eq!(migrate(&new, &root), Some(v1.clone()));
        assert_eq!(std::fs::read_to_string(new.join("progress.txt")).unwrap(), "v1");
        // the new folder has progress now: nothing moves again
        put(&app, "progress.txt", "2.0");
        assert_eq!(migrate(&new, &root), None);
        // 2.0's folder wins over v1, settings and icons come along, the old files stay
        std::fs::remove_dir_all(&new).unwrap();
        put(&app, "config.ini", "key = F11");
        put(&app, r"icons\5.png", "png");
        assert_eq!(migrate(&new, &root), Some(app.clone()));
        assert_eq!(std::fs::read_to_string(new.join("progress.txt")).unwrap(), "2.0");
        assert!(new.join("config.ini").exists() && new.join(r"icons\5.png").exists());
        assert!(app.join("progress.txt").exists());
        // the AppData folder itself never moves into itself
        assert_eq!(migrate(&app, &root), None);
        let _ = std::fs::remove_dir_all(&root);
    }
}
