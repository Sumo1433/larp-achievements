//! In the game: hooks the title's libHttpClient import slots to read achievement updates,
//! keeps the progress file, and shows the toast and the list in topmost windows over the game.
use crate::draw::{self, Canvas};
use crate::state::{self, Progress};
use crate::win::*;
use std::ffi::{c_char, c_void, CStr};
use std::io::Write;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// Import slot RVAs in game_scarlett_master.exe (libHttpClient.GDK.dll thunks), see iat-notes.txt.
const SLOT_SET_BODY_BYTES: usize = 0x6794070;
const SLOT_SET_BODY_STRING: usize = 0x6794078;
// Exports of libhttpclient.gdk.dll: both slots must lead into one libHttpClient image at these
// offsets, else this is another game or library build and nothing is touched.
const RVA_SET_BODY_BYTES: usize = 0x2d10;
const RVA_SET_BODY_STRING: usize = 0x5c00;

static TX: OnceLock<Mutex<Sender<(u32, u32)>>> = OnceLock::new();
static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
static mut ORIG_BYTES: usize = 0;
static mut ORIG_STRING: usize = 0;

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

fn on_body(b: &[u8]) {
    // Only achievement bodies are parsed; everything else passes untouched.
    if b.len() > 64 * 1024 || !b.windows(14).any(|w| w == b"progressUpdate") {
        return;
    }
    if let (Ok(s), Some(tx)) = (std::str::from_utf8(b), TX.get()) {
        for u in state::parse_update(s) {
            let _ = tx.lock().map(|t| t.send(u));
        }
    }
}

unsafe extern "system" fn set_body_bytes(call: *mut c_void, body: *const u8, size: u32) -> i32 {
    if !body.is_null() {
        on_body(std::slice::from_raw_parts(body, size as usize));
    }
    let f: unsafe extern "system" fn(*mut c_void, *const u8, u32) -> i32 = std::mem::transmute(ORIG_BYTES);
    f(call, body, size)
}

unsafe extern "system" fn set_body_string(call: *mut c_void, body: *const c_char) -> i32 {
    if !body.is_null() {
        on_body(CStr::from_ptr(body).to_bytes());
    }
    let f: unsafe extern "system" fn(*mut c_void, *const c_char) -> i32 = std::mem::transmute(ORIG_STRING);
    f(call, body)
}

unsafe fn find_image() -> Option<usize> {
    let mut mods = vec![std::ptr::null_mut::<c_void>(); 1024];
    let mut needed = 0u32;
    if K32EnumProcessModules(GetCurrentProcess(), mods.as_mut_ptr(), (mods.len() * 8) as u32, &mut needed) == 0 {
        return None;
    }
    for &m in &mods[..(needed as usize / 8).min(mods.len())] {
        let mut name = [0u16; 260];
        let n = K32GetModuleBaseNameW(GetCurrentProcess(), m, name.as_mut_ptr(), 260) as usize;
        if String::from_utf16_lossy(&name[..n]).to_ascii_lowercase().starts_with("larp-image-") {
            return Some(m as usize);
        }
    }
    None
}

/// Committed, readable memory (a slot still holding a name RVA points nowhere).
unsafe fn readable(a: usize) -> bool {
    let mut mbi = [0usize; 6];
    if a < 0x10000 || VirtualQuery(a as *const c_void, &mut mbi, 48) == 0 {
        return false;
    }
    let (state, protect) = (mbi[4] as u32, (mbi[4] >> 32) as u32);
    state == 0x1000 && protect != 0 && protect & 0x101 == 0
}

unsafe fn patch(slot: usize, hook: usize) -> usize {
    let p = slot as *mut usize;
    let mut old = 0u32;
    VirtualProtect(p.cast(), 8, 0x04, &mut old);
    let orig = p.read_volatile();
    p.write_volatile(hook);
    VirtualProtect(p.cast(), 8, old, &mut old);
    orig
}

unsafe fn install_hooks() {
    let image = loop {
        if let Some(b) = find_image() {
            break b;
        }
        std::thread::sleep(Duration::from_millis(200));
    };
    let slot = image + SLOT_SET_BODY_BYTES;
    let started = Instant::now();
    loop {
        let base = (slot as *const usize).read_volatile().wrapping_sub(RVA_SET_BODY_BYTES);
        if readable(base) && (base as *const u16).read() == 0x5a4d {
            let other = ((image + SLOT_SET_BODY_STRING) as *const usize).read_volatile().wrapping_sub(RVA_SET_BODY_STRING);
            if other != base {
                log("unknown game or libHttpClient build (import slots do not match); achievements off");
                return;
            }
            break;
        }
        if started.elapsed() > Duration::from_secs(600) {
            log("libHttpClient slots never bound (unknown game build?); achievements off");
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    ORIG_BYTES = patch(slot, set_body_bytes as *const () as usize);
    ORIG_STRING = patch(image + SLOT_SET_BODY_STRING, set_body_string as *const () as usize);
    log(&format!("hooks in place (image {image:#x})"));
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

/// Client rect of the game window in screen pixels.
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

fn layer(win: HANDLE, c: &Canvas, x: i32, y: i32, alpha: u8) {
    unsafe {
        let blend = BLENDFUNCTION { op: 0, flags: 0, alpha, format: 1 };
        let pos = POINT { x, y };
        let size = SIZE { cx: c.w, cy: c.h };
        let src = POINT::default();
        UpdateLayeredWindow(win, std::ptr::null_mut(), &pos, &size, c.dc, &src, 0, &blend, 2);
        SetWindowPos(win, -1isize as HANDLE, 0, 0, 0, 0, 0x1 | 0x2 | 0x10 | 0x40); // topmost, no move/size/activate, show
    }
}

fn new_window(class: &[u16]) -> HANDLE {
    // layered | transparent (clicks pass) | topmost | toolwindow | noactivate
    unsafe {
        CreateWindowExW(0x80000 | 0x20 | 0x8 | 0x80 | 0x0800_0000, class.as_ptr(), class.as_ptr(), 0x8000_0000,
            0, 0, 1, 1, std::ptr::null_mut(), std::ptr::null_mut(), GetModuleHandleW(std::ptr::null()), std::ptr::null_mut())
    }
}

/// An Xbox-like two-note chime (synthesised), as an in-memory WAV.
fn chime() -> Vec<u8> {
    let rate = 44100u32;
    let n = (rate as f32 * 1.1) as usize;
    let mut pcm = Vec::with_capacity(n * 2);
    for i in 0..n {
        let t = i as f32 / rate as f32;
        let note = |start: f32, f: f32| {
            if t < start { return 0.0; }
            let u = t - start;
            let env = (u / 0.006).min(1.0) * (-u / 0.28).exp();
            env * ((std::f32::consts::TAU * f * u).sin() + 0.3 * (std::f32::consts::TAU * 2.0 * f * u).sin())
        };
        let v = 0.22 * (note(0.0, 987.8) + note(0.11, 1318.5));
        pcm.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32000.0) as i16).to_le_bytes());
    }
    let mut w = Vec::new();
    w.extend_from_slice(b"RIFF");
    w.extend_from_slice(&(36 + pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(b"WAVEfmt ");
    w.extend_from_slice(&16u32.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&1u16.to_le_bytes());
    w.extend_from_slice(&rate.to_le_bytes());
    w.extend_from_slice(&(rate * 2).to_le_bytes());
    w.extend_from_slice(&2u16.to_le_bytes());
    w.extend_from_slice(&16u16.to_le_bytes());
    w.extend_from_slice(b"data");
    w.extend_from_slice(&(pcm.len() as u32).to_le_bytes());
    w.extend_from_slice(&pcm);
    w
}

struct Pad(Option<unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32>);

impl Pad {
    fn new() -> Pad {
        unsafe {
            let m = LoadLibraryW(wide("xinput1_4.dll").as_ptr());
            let f = if m.is_null() { std::ptr::null_mut() } else { GetProcAddress(m, b"XInputGetState\0".as_ptr()) };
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

const TOAST_IN: f32 = 0.25;
const TOAST_HOLD: f32 = 5.5;
const TOAST_OUT: f32 = 0.45;

fn ui(rx: Receiver<(u32, u32)>) {
    let class = wide("VictoryAchievements");
    let wc = WNDCLASSW { style: 0, wndproc, cls_extra: 0, wnd_extra: 0, instance: unsafe { GetModuleHandleW(std::ptr::null()) },
        icon: std::ptr::null_mut(), cursor: std::ptr::null_mut(), background: std::ptr::null_mut(),
        menu_name: std::ptr::null(), class_name: class.as_ptr() };
    unsafe { RegisterClassW(&wc) };
    let toast_win = new_window(&class);
    let list_win = new_window(&class);
    unsafe { OURS = [toast_win as usize, list_win as usize] };

    let path = state::file();
    let first_run = !path.exists();
    let mut progress = std::fs::read_to_string(&path).map(|t| Progress::from_text(&t)).unwrap_or_else(|_| Progress::new());
    let (n, score) = progress.unlocked();
    log(&format!("loaded {n} unlocked, {score} G{}", if first_run { " (first run: importing silently)" } else { "" }));
    let mut silent_until: Option<Instant> = None;
    let sound = chime();
    let sound_w: Vec<u16> = sound.chunks(2).map(|c| u16::from_le_bytes([c[0], *c.get(1).unwrap_or(&0)])).collect();

    let icons = crate::icons::load_all(&state::dir().join("icons"));
    log(&format!("{} icons", icons.iter().filter(|i| i.is_some()).count()));
    let pad = Pad::new();
    let mut game: HANDLE = std::ptr::null_mut();
    let mut last_find = Instant::now() - Duration::from_secs(10);
    let mut queue: std::collections::VecDeque<usize> = Default::default();
    let mut toast: Option<(Canvas, Instant, f32)> = None;
    let mut list_open = false;
    let mut list_page = 0usize;
    let mut list_dirty = false;
    let mut prev_keys = [false; 3];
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

        // updates from the game
        let mut changed = false;
        while let Ok((id, pct)) = rx.try_recv() {
            if !(1..=crate::state::COUNT as u32).contains(&id) {
                continue;
            }
            if first_run && silent_until.is_none() {
                silent_until = Some(Instant::now() + Duration::from_secs(90));
            }
            let before = progress.items.get(id as usize - 1).copied();
            let newly = progress.apply(id, pct, now());
            changed |= progress.items.get(id as usize - 1).copied() != before;
            let silent = silent_until.is_some_and(|t| Instant::now() < t);
            if newly {
                log(&format!("unlocked {id} {}{}", crate::data::LIST[id as usize - 1].0, if silent { " (import)" } else { "" }));
                if !silent {
                    queue.push_back(id as usize - 1);
                }
            }
        }
        if changed {
            let _ = std::fs::create_dir_all(state::dir());
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, progress.to_text()).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
            list_dirty = true;
        }

        let rect = client(game);
        let focused = !game.is_null() && unsafe { GetForegroundWindow() } == game;

        // input: F7 / LB+RB+d-pad down toggle (L3+R3 is the game's focus mode, LB+RB+View larp's menu); PgUp/PgDn / d-pad left/right page
        let key = |vk: i32| unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000 != 0;
        let keys = [focused && key(0x76), focused && key(0x21), focused && key(0x22)];
        let pressed = |i: usize| keys[i] && !prev_keys[i];
        let b = if focused { pad.buttons() } else { 0 };
        let pad_down = |mask: u16| b & mask == mask && prev_pad & mask != mask;
        if pressed(0) || pad_down(0x2 | 0x100 | 0x200) {
            list_open = !list_open;
            list_dirty = true;
        }
        if list_open && (pressed(1) || pad_down(0x4)) && list_page > 0 {
            list_page -= 1;
            list_dirty = true;
        }
        if list_open && (pressed(2) || pad_down(0x8)) && list_page + 1 < draw::pages() {
            list_page += 1;
            list_dirty = true;
        }
        prev_keys = keys;
        prev_pad = b;

        // list
        match (list_open && focused, rect) {
            (true, Some(r)) if list_dirty => {
                let ch = (r.bottom - r.top) as f32;
                let s = (ch / 1080.0).clamp(0.6, 2.0).min(ch * 0.94 / 808.0);
                let c = draw::list(&progress, &icons, list_page, s);
                let x = r.left + (r.right - r.left - c.w) / 2;
                let y = r.top + (r.bottom - r.top - c.h) / 2;
                layer(list_win, &c, x, y, 255);
                list_dirty = false;
            }
            (true, Some(_)) => {}
            _ => {
                if list_open && !focused {
                    list_open = false;
                }
                unsafe { ShowWindow(list_win, 0) };
                list_dirty = true;
            }
        }

        // toast
        if toast.is_none() {
            if let (Some(id), Some(r)) = (queue.front().copied(), rect) {
                queue.pop_front();
                let s = ((r.bottom - r.top) as f32 / 1080.0).clamp(0.6, 2.0);
                toast = Some((draw::toast(id, icons[id].as_ref(), s), Instant::now(), s));
                unsafe { PlaySoundW(sound_w.as_ptr(), std::ptr::null_mut(), 0x4 | 0x1 | 0x2) };
            }
        }
        if let Some((c, t0, s)) = &toast {
            let t = t0.elapsed().as_secs_f32();
            let a = if t < TOAST_IN { t / TOAST_IN } else if t < TOAST_IN + TOAST_HOLD { 1.0 } else { 1.0 - (t - TOAST_IN - TOAST_HOLD) / TOAST_OUT };
            match rect {
                Some(r) if a > 0.0 => {
                    let rise = ((1.0 - a.min(1.0)) * 18.0 * s) as i32;
                    let x = r.left + (r.right - r.left - c.w) / 2;
                    let y = r.bottom - c.h - ((r.bottom - r.top) as f32 * 0.07) as i32 + rise;
                    layer(toast_win, c, x, y, (a.clamp(0.0, 1.0) * 255.0) as u8);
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

/// Feeds an update as if the game had sent it (for testing outside the game).
pub fn inject(id: u32, pct: u32) {
    if let Some(tx) = TX.get() {
        let _ = tx.lock().map(|t| t.send((id, pct)));
    }
}

pub fn start() {
    let dir = state::dir();
    let _ = std::fs::create_dir_all(&dir);
    *LOG.lock().unwrap() = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("achievements.log")).ok();
    let (tx, rx) = channel();
    let _ = TX.set(Mutex::new(tx));
    std::thread::spawn(|| unsafe { install_hooks() });
    std::thread::spawn(move || ui(rx));
}

#[no_mangle]
extern "system" fn DllMain(_h: *mut c_void, reason: u32, _r: *mut c_void) -> i32 {
    if reason == 1 {
        start();
    }
    1
}
