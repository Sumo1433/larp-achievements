// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Gamepads: Xbox ones through XInput, DualSense, DualSense Edge and DualShock 4 read straight
//! from their HID reports, so they work without Steam or DS4Windows. Both come out as XInput
//! button bits, so the list reacts the same to either.

/// What the player pressed last: the list's hints show its buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Device {
    #[default]
    Keys,
    Xbox,
    PlayStation,
}

pub const UP: u16 = 0x1;
pub const DOWN: u16 = 0x2;
pub const LEFT: u16 = 0x4;
pub const RIGHT: u16 = 0x8;
pub const START: u16 = 0x10;
pub const BACK: u16 = 0x20;
pub const L3: u16 = 0x40;
pub const R3: u16 = 0x80;
pub const LB: u16 = 0x100;
pub const RB: u16 = 0x200;
/// The Guide / PS button (XInput keeps this bit for it).
pub const HOME: u16 = 0x400;
/// The touchpad click (a bit XInput leaves unused).
pub const TOUCHPAD: u16 = 0x800;
pub const A: u16 = 0x1000;
pub const B: u16 = 0x2000;
pub const X: u16 = 0x4000;
pub const Y: u16 = 0x8000;

const SONY: u16 = 0x054c;
const DUALSHOCK4: [u16; 2] = [0x05c4, 0x09cc];
const DUALSENSE: [u16; 2] = [0x0ce6, 0x0df2]; // DualSense, DualSense Edge

/// Whether a USB id is a pad `ps_buttons` understands.
pub fn is_playstation(vendor: u16, product: u16) -> bool {
    vendor == SONY && (DUALSHOCK4.contains(&product) || DUALSENSE.contains(&product))
}

/// The buttons of one input report from a PlayStation pad, as XInput bits.
/// DualSense: report 0x01 over USB (buttons at 8..11) or 0x31 over Bluetooth (one byte later);
/// over Bluetooth before a game asks for the full report, and on DualShock 4 over USB, the short
/// 0x01 report has them at 5..8; DualShock 4 over Bluetooth sends 0x11, two bytes later.
pub fn ps_buttons(product: u16, r: &[u8]) -> Option<u16> {
    let dualsense = DUALSENSE.contains(&product);
    let at = match (r.first()?, r.len()) {
        (0x01, n) if dualsense && n >= 64 => 8,
        (0x01, _) => 5,
        (0x31, _) if dualsense => 9,
        (0x11, _) => 7,
        _ => return None,
    };
    let (b0, b1, b2) = (*r.get(at)?, *r.get(at + 1)?, *r.get(at + 2)?);
    // the d-pad is a hat: 0 up, then clockwise in eighths, 8 none
    let hat = [UP, UP | RIGHT, RIGHT, RIGHT | DOWN, DOWN, DOWN | LEFT, LEFT, LEFT | UP];
    let mut b = hat.get((b0 & 0xf) as usize).copied().unwrap_or(0);
    for (bit, x) in [(0x10, X), (0x20, A), (0x40, B), (0x80, Y)] {
        if b0 & bit != 0 {
            b |= x;
        }
    }
    for (bit, x) in [(0x01, LB), (0x02, RB), (0x10, BACK), (0x20, START), (0x40, L3), (0x80, R3)] {
        if b1 & bit != 0 {
            b |= x;
        }
    }
    for (bit, x) in [(0x01, HOME), (0x02, TOUCHPAD)] {
        if b2 & bit != 0 {
            b |= x;
        }
    }
    Some(b)
}

/// Which device a press came from: buttons that went down on a PlayStation pad win over the same
/// press seen through XInput (Steam and DS4Windows show a PlayStation pad there too).
pub fn pressed_on(xbox_new: u16, ps_new: u16) -> Option<Device> {
    if ps_new != 0 {
        Some(Device::PlayStation)
    } else if xbox_new != 0 {
        Some(Device::Xbox)
    } else {
        None
    }
}

#[cfg(windows)]
pub use pads::Pads;

#[cfg(windows)]
mod pads {
    use crate::win::*;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    type GetState = unsafe extern "system" fn(u32, *mut XINPUT_STATE) -> u32;

    /// Every pad plugged in, checked again for new ones every two seconds.
    pub struct Pads {
        xinput: Option<GetState>,
        connected: [bool; 4],
        last_scan: Instant,
        /// PlayStation pads by device path: their buttons, and bit 16 while the pad is there.
        ps: Arc<Mutex<HashMap<Vec<u16>, Arc<AtomicU32>>>>,
    }

    const ALIVE: u32 = 1 << 16;

    impl Pads {
        pub fn start() -> Pads {
            let xinput = unsafe {
                let m = LoadLibraryW(wide("xinput1_4.dll").as_ptr());
                let f = if m.is_null() { std::ptr::null_mut() } else { GetProcAddress(m, c"XInputGetState".as_ptr().cast()) };
                (!f.is_null()).then(|| std::mem::transmute::<*mut std::ffi::c_void, GetState>(f))
            };
            let ps: Arc<Mutex<HashMap<Vec<u16>, Arc<AtomicU32>>>> = Arc::default();
            let watch = ps.clone();
            std::thread::spawn(move || loop {
                scan(&watch);
                std::thread::sleep(Duration::from_secs(2));
            });
            Pads { xinput, connected: [true; 4], last_scan: Instant::now(), ps }
        }

        /// Buttons held now: on Xbox pads, and on PlayStation pads.
        pub fn buttons(&mut self) -> (u16, u16) {
            let mut xbox = 0;
            if let Some(get) = self.xinput {
                // asking an empty slot is slow, so those wait for the next scan
                let rescan = self.last_scan.elapsed() > Duration::from_secs(2);
                if rescan {
                    self.last_scan = Instant::now();
                }
                for (i, on) in self.connected.iter_mut().enumerate() {
                    if *on || rescan {
                        let mut s = XINPUT_STATE::default();
                        *on = unsafe { get(i as u32, &mut s) } == 0;
                        if *on {
                            xbox |= s.buttons;
                        }
                    }
                }
            }
            let ps = self.ps.lock().map_or(0, |m| m.values().fold(0, |a, s| a | s.load(Ordering::Relaxed) as u16));
            (xbox, ps)
        }
    }

    /// Opens PlayStation pads that are not open yet; each gets a thread reading its reports.
    fn scan(open: &Arc<Mutex<HashMap<Vec<u16>, Arc<AtomicU32>>>>) {
        open.lock().map(|mut m| m.retain(|_, s| s.load(Ordering::Relaxed) & ALIVE != 0)).ok();
        for path in hid_paths() {
            if open.lock().map_or(true, |m| m.contains_key(&path)) {
                continue;
            }
            let h = unsafe { CreateFileW(path.as_ptr(), GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null_mut(), OPEN_EXISTING, 0, std::ptr::null_mut()) };
            if h == INVALID_HANDLE_VALUE {
                continue;
            }
            let mut a = HIDD_ATTRIBUTES { size: std::mem::size_of::<HIDD_ATTRIBUTES>() as u32, ..Default::default() };
            if unsafe { HidD_GetAttributes(h, &mut a) } == 0 || !super::is_playstation(a.vendor, a.product) {
                unsafe { CloseHandle(h) };
                continue;
            }
            crate::runtime::log(&format!("PlayStation pad found ({:04x}:{:04x})", a.vendor, a.product));
            let state = Arc::new(AtomicU32::new(ALIVE));
            if let Ok(mut m) = open.lock() {
                m.insert(path, state.clone());
            }
            let (product, h) = (a.product, h as usize);
            std::thread::spawn(move || {
                let mut buf = [0u8; 128];
                loop {
                    let mut got = 0u32;
                    if unsafe { ReadFile(h as HANDLE, buf.as_mut_ptr().cast(), buf.len() as u32, &mut got, std::ptr::null_mut()) } == 0 {
                        break; // unplugged
                    }
                    if let Some(b) = super::ps_buttons(product, &buf[..got as usize]) {
                        state.store(ALIVE | b as u32, Ordering::Relaxed);
                    }
                }
                state.store(0, Ordering::Relaxed);
                unsafe { CloseHandle(h as HANDLE) };
                crate::runtime::log("PlayStation pad gone");
            });
        }
    }

    /// Device paths of every HID device present, each ending in a 0.
    fn hid_paths() -> Vec<Vec<u16>> {
        let mut out = Vec::new();
        unsafe {
            let mut guid = GUID::default();
            HidD_GetHidGuid(&mut guid);
            let set = SetupDiGetClassDevsW(&guid, std::ptr::null(), std::ptr::null_mut(), DIGCF_PRESENT | DIGCF_DEVICEINTERFACE);
            if set == INVALID_HANDLE_VALUE {
                return out;
            }
            let mut i = 0;
            loop {
                let mut d = SP_DEVICE_INTERFACE_DATA { size: std::mem::size_of::<SP_DEVICE_INTERFACE_DATA>() as u32, ..Default::default() };
                if SetupDiEnumDeviceInterfaces(set, std::ptr::null_mut(), &guid, i, &mut d) == 0 {
                    break;
                }
                i += 1;
                // the detail is a u32 size followed by the path; 8 is its size on 64-bit
                let mut buf = vec![0u32; 512];
                buf[0] = if cfg!(target_pointer_width = "64") { 8 } else { 6 };
                if SetupDiGetDeviceInterfaceDetailW(set, &d, buf.as_mut_ptr().cast(), (buf.len() * 4) as u32, std::ptr::null_mut(), std::ptr::null_mut()) == 0 {
                    continue;
                }
                let words = std::slice::from_raw_parts(buf.as_ptr().cast::<u16>().add(2), buf.len() * 2 - 2);
                let end = words.iter().position(|c| *c == 0).unwrap_or(words.len());
                out.push(words[..=end.min(words.len() - 1)].to_vec());
            }
            SetupDiDestroyDeviceInfoList(set);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_playstation_reports() {
        // DualSense over USB: cross and L1 held, d-pad down, PS pressed
        let mut usb = [0u8; 64];
        usb[0] = 0x01;
        usb[8] = 0x20 | 4;
        usb[9] = 0x01;
        usb[10] = 0x01;
        assert_eq!(ps_buttons(0x0ce6, &usb), Some(A | LB | DOWN | HOME));
        // the same over Bluetooth, full report: one byte later
        let mut bt = [0u8; 78];
        bt[0] = 0x31;
        bt[9] = 0x20 | 4;
        bt[10] = 0x01;
        bt[11] = 0x01;
        assert_eq!(ps_buttons(0x0df2, &bt), Some(A | LB | DOWN | HOME));
        // DualSense short Bluetooth report and DualShock 4 over USB: buttons at 5; nothing held
        let mut short = [0u8; 10];
        short[0] = 0x01;
        short[5] = 8;
        assert_eq!(ps_buttons(0x0ce6, &short), Some(0));
        // DualShock 4 over Bluetooth: triangle, R1, touchpad, d-pad up-left
        let mut ds4 = [0u8; 78];
        ds4[0] = 0x11;
        ds4[7] = 0x80 | 7;
        ds4[8] = 0x02;
        ds4[9] = 0x02;
        assert_eq!(ps_buttons(0x05c4, &ds4), Some(Y | RB | TOUCHPAD | UP | LEFT));
        assert_eq!(ps_buttons(0x0ce6, &[0x05, 1, 2]), None);
        assert!(is_playstation(0x054c, 0x0df2) && !is_playstation(0x045e, 0x0b13));
    }

    #[test]
    fn playstation_wins_a_shared_press() {
        assert_eq!(pressed_on(A, A), Some(Device::PlayStation));
        assert_eq!(pressed_on(A, 0), Some(Device::Xbox));
        assert_eq!(pressed_on(0, 0), None);
    }
}
