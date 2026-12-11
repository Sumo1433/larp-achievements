// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Tries the mod on Windows without the game: a stand-in game window, then reports fed in as
//! the game would send them. Set ACH_DIR to a scratch folder first.
//!
//! `cargo run --release --example live -- 1500:20:100 3000:34:74 1500:50:100`  (wait ms : id : percent)

#[cfg(not(windows))]
fn main() {
    eprintln!("the live check runs on Windows; use the preview example here");
}

#[cfg(windows)]
fn main() {
    use achievements::win::*;
    use std::time::{Duration, Instant};

    unsafe extern "system" fn proc_(h: HANDLE, m: u32, w: usize, l: isize) -> isize {
        DefWindowProcW(h, m, w, l)
    }
    let class = wide("StandInGame");
    unsafe {
        let wc = WNDCLASSW { style: 0, wndproc: proc_, cls_extra: 0, wnd_extra: 0, instance: GetModuleHandleW(std::ptr::null()),
            icon: std::ptr::null_mut(), cursor: std::ptr::null_mut(), background: 6usize as HANDLE, menu_name: std::ptr::null(),
            class_name: class.as_ptr() };
        RegisterClassW(&wc);
        // WS_OVERLAPPEDWINDOW | WS_VISIBLE
        let h = CreateWindowExW(0, class.as_ptr(), class.as_ptr(), 0x00CF_0000 | 0x1000_0000, 100, 60, 1600, 900,
            std::ptr::null_mut(), std::ptr::null_mut(), GetModuleHandleW(std::ptr::null()), std::ptr::null_mut());
        assert!(!h.is_null());
    }
    achievements::runtime::start(false);
    let pump = |ms: u64| {
        let end = Instant::now() + Duration::from_millis(ms);
        while Instant::now() < end {
            unsafe {
                let mut m: MSG = std::mem::zeroed();
                while PeekMessageW(&mut m, std::ptr::null_mut(), 0, 0, 1) != 0 {
                    TranslateMessage(&m);
                    DispatchMessageW(&m);
                }
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let steps: Vec<(u64, u32, u32)> = std::env::args()
        .skip(1)
        .filter_map(|a| {
            let v: Vec<u64> = a.split(':').filter_map(|x| x.parse().ok()).collect();
            (v.len() == 3).then(|| (v[0], v[1] as u32, v[2] as u32))
        })
        .collect();
    for (wait, id, pct) in steps {
        pump(wait);
        achievements::runtime::inject(id, pct);
    }
    pump(12000);
}
