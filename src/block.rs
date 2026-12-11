// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! While the list is open, the game sees no keys and an idle pad, so browsing the list does not
//! also drive the game. The port reads input through `XInputGetState` and `GetAsyncKeyState`;
//! those two pass through the mod in every module that imports them by name (the mod's own reads
//! keep going straight to Windows).
use crate::hook::{modules, swap};
use crate::win::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

static ON: AtomicBool = AtomicBool::new(false);
static NEXT_XINPUT: AtomicUsize = AtomicUsize::new(0);
static NEXT_KEYS: AtomicUsize = AtomicUsize::new(0);

/// Turns the block on (list open) or off.
pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

unsafe extern "system" fn xinput_get_state(slot: u32, s: *mut XINPUT_STATE) -> u32 {
    let next: unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32 = std::mem::transmute(NEXT_XINPUT.load(Ordering::Acquire));
    let r = next(slot, s);
    if r == 0 && ON.load(Ordering::Relaxed) && !s.is_null() {
        // still connected, nothing held: the game does not pause for a lost pad
        let packet = (*s).packet;
        *s = XINPUT_STATE { packet, ..Default::default() };
    }
    r
}

unsafe extern "system" fn get_async_key_state(vk: i32) -> i16 {
    let next: unsafe extern "system" fn(i32) -> i16 = std::mem::transmute(NEXT_KEYS.load(Ordering::Acquire));
    let r = next(vk);
    if ON.load(Ordering::Relaxed) {
        0
    } else {
        r
    }
}

const XINPUT: [&str; 3] = ["xinput1_4.dll", "xinput1_3.dll", "xinput9_1_0.dll"];

/// Takes the slots in the modules loaded so far, and again a few times while the port loads.
pub fn install(log: &dyn Fn(&str)) {
    let own = own_base();
    let mut done = std::collections::HashSet::new();
    for round in 0..30 {
        for m in modules() {
            let system = m.path.to_string_lossy().to_ascii_lowercase().contains("\\windows\\");
            if m.base == own || system || done.contains(&m.base) {
                continue;
            }
            let base = m.base;
            let mem = move |rva: u32, len: usize| read_memory(base + rva as usize, len);
            let mut took = Vec::new();
            let wanted = XINPUT.iter().map(|d| (*d, "XInputGetState", xinput_get_state as *const () as usize, &NEXT_XINPUT))
                .chain([("user32.dll", "GetAsyncKeyState", get_async_key_state as *const () as usize, &NEXT_KEYS)]);
            for (dll, name, hook, next) in wanted {
                let Some(Some(rva)) = crate::pe::import_slots(&mem, dll, &[name]).map(|s| s[0]) else { continue };
                let slot = base + rva as usize;
                let cur = unsafe { (slot as *const usize).read_volatile() };
                // not bound yet, already ours, or another mod's: left alone
                if !executable(cur) || cur == hook || !crate::hook::target_is_export(cur, name) {
                    continue;
                }
                // Windows' own function, the same from every module: the first one found is called
                let _ = next.compare_exchange(0, cur, Ordering::AcqRel, Ordering::Acquire);
                if unsafe { swap(slot, hook) }.is_some() {
                    took.push(name);
                }
            }
            if !took.is_empty() {
                log(&format!("game input held while the list is open: {} in {}", took.join(", "), m.name));
                done.insert(m.base);
            }
        }
        std::thread::sleep(Duration::from_secs(if round < 10 { 1 } else { 10 }));
    }
}

fn own_base() -> usize {
    let mut m: HANDLE = std::ptr::null_mut();
    unsafe { GetModuleHandleExW(0x4 | 0x2, own_base as *const () as *const u16, &mut m) };
    m as usize
}
