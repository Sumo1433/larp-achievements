// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! While the list is open, the game sees no keys and an idle pad, so browsing the list does not
//! also drive the game. The port reads input through `XInputGetState` and `GetAsyncKeyState`;
//! the mod puts a jump at the start of Windows' own `GetAsyncKeyState` and `XInputGetState`
//! (xinput1_4), so every caller goes through it, also hooks other mods put in the import slots
//! later (CptnTrainer does). The mod's own thread still gets the real state. Where a function
//! does not start as expected (someone patched it already), the import slots of every module
//! that imports it by name are taken instead.
use crate::hook::{modules, swap};
use crate::win::*;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

static ON: AtomicBool = AtomicBool::new(false);
static NEXT_XINPUT: AtomicUsize = AtomicUsize::new(0);
static NEXT_KEYS: AtomicUsize = AtomicUsize::new(0);
/// What the jumps call for the real state: win32u's NtUserGetAsyncKeyState, xinput1_4's XInputGetStateEx.
static NT_KEYS: AtomicUsize = AtomicUsize::new(0);
static PAD_EX: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    static OWN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Marks the calling thread as the mod's: its reads are never held.
pub fn own_thread() {
    OWN.with(|o| o.set(true));
}

fn held() -> bool {
    ON.load(Ordering::Relaxed) && !OWN.with(|o| o.get())
}

/// Turns the block on (list open) or off.
pub fn set(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

unsafe extern "system" fn keys_jump(vk: i32) -> i16 {
    let real: unsafe extern "system" fn(i32) -> i16 = std::mem::transmute(NT_KEYS.load(Ordering::Acquire));
    let r = real(vk);
    if held() { 0 } else { r }
}

unsafe extern "system" fn pad_jump(slot: u32, s: *mut XINPUT_STATE) -> u32 {
    let real: unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32 = std::mem::transmute(PAD_EX.load(Ordering::Acquire));
    let r = real(slot, s);
    if r == 0 && !s.is_null() {
        // XInputGetState never reports the Guide button, the Ex one does
        (*s).buttons &= !0x0400;
        if held() {
            let packet = (*s).packet;
            *s = XINPUT_STATE { packet, ..Default::default() };
        }
    }
    r
}

/// Writes `mov rax, to; jmp rax` over the start of `at` if it starts as Windows ships it
/// (`mov [rsp+8], rbx`); false when it does not or the page cannot be written.
unsafe fn jump(at: usize, to: usize) -> bool {
    let p = at as *mut u8;
    if at == 0 || !executable(at) || std::slice::from_raw_parts(p, 5) != [0x48, 0x89, 0x5c, 0x24, 0x08] {
        return false;
    }
    let mut code = [0x48u8, 0xB8, 0, 0, 0, 0, 0, 0, 0, 0, 0xFF, 0xE0];
    code[2..10].copy_from_slice(&to.to_le_bytes());
    let mut old = 0u32;
    if VirtualProtect(p.cast(), code.len(), 0x40, &mut old) == 0 {
        return false;
    }
    // a thread arriving meanwhile waits on a jump to itself until the rest is written
    (p as *mut u16).write_volatile(0xFEEB);
    std::ptr::copy_nonoverlapping(code.as_ptr().add(2), p.add(2), code.len() - 2);
    (p as *mut u16).write_volatile(u16::from_le_bytes([code[0], code[1]]));
    VirtualProtect(p.cast(), code.len(), old, &mut old);
    FlushInstructionCache(GetCurrentProcess(), p.cast(), code.len());
    true
}

/// Puts the jumps in; which functions still need the import slots.
fn jumps(log: &dyn Fn(&str)) -> (bool, bool) {
    unsafe {
        let proc = |dll: &str, name: &std::ffi::CStr| {
            let m = LoadLibraryW(wide(dll).as_ptr());
            if m.is_null() { 0 } else { GetProcAddress(m, name.as_ptr().cast()) as usize }
        };
        NT_KEYS.store(proc("win32u.dll", c"NtUserGetAsyncKeyState"), Ordering::Release);
        let x = LoadLibraryW(wide("xinput1_4.dll").as_ptr());
        // ordinal 100: XInputGetStateEx
        PAD_EX.store(if x.is_null() { 0 } else { GetProcAddress(x, 100 as *const u8) as usize }, Ordering::Release);
        let keys = NT_KEYS.load(Ordering::Acquire) != 0
            && jump(proc("user32.dll", c"GetAsyncKeyState"), keys_jump as *const () as usize);
        let pad = PAD_EX.load(Ordering::Acquire) != 0
            && jump(proc("xinput1_4.dll", c"XInputGetState"), pad_jump as *const () as usize);
        let named = |on: bool, n: &'static str| on.then_some(n);
        let on: Vec<&str> = [named(keys, "GetAsyncKeyState"), named(pad, "XInputGetState (xinput1_4)")].into_iter().flatten().collect();
        if !on.is_empty() {
            log(&format!("game input held while the list is open: {} at the start", on.join(", ")));
        }
        (!keys, !pad)
    }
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
    let (keys_slots, pad14_slots) = jumps(log);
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
            let wanted = XINPUT.iter().filter(|d| pad14_slots || **d != "xinput1_4.dll").map(|d| (*d, "XInputGetState", xinput_get_state as *const () as usize, &NEXT_XINPUT))
                .chain(keys_slots.then_some(("user32.dll", "GetAsyncKeyState", get_async_key_state as *const () as usize, &NEXT_KEYS)));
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
