// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! Decoding icon files. In the game, Windows Imaging Component reads PNG, JPEG, WebP and BMP;
//! off Windows (previews) PNG is read with the png crate.
use crate::gfx::Image;
use std::path::Path;

#[cfg(windows)]
mod imp {
    use crate::gfx::Image;
    use std::ffi::c_void;

    #[repr(C)]
    struct Guid(u32, u16, u16, [u8; 8]);
    const CLSID_WIC_FACTORY: Guid = Guid(0xcacaf262, 0x9370, 0x4615, [0xa1, 0x3b, 0x9f, 0x55, 0x39, 0xda, 0x4c, 0x0a]);
    const IID_WIC_FACTORY: Guid = Guid(0xec5ec8a9, 0xc395, 0x4314, [0x9c, 0x77, 0x54, 0xd7, 0xa9, 0x35, 0xff, 0x70]);
    const FMT_32BPP_BGRA: Guid = Guid(0x6fddc324, 0x4e03, 0x4bfe, [0xb1, 0x85, 0x3d, 0x77, 0x76, 0x8d, 0xc9, 0x0f]);

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(r: *mut c_void, flags: u32) -> i32;
        fn CoCreateInstance(clsid: *const Guid, outer: *mut c_void, ctx: u32, iid: *const Guid, out: *mut *mut c_void) -> i32;
    }

    /// Method `i` of a COM object's vtable.
    unsafe fn m<F: Copy>(obj: *mut c_void, i: usize) -> F {
        let vt = *(obj as *const *const usize);
        std::mem::transmute_copy(&*vt.add(i))
    }
    unsafe fn release(obj: *mut c_void) {
        if !obj.is_null() {
            m::<unsafe extern "system" fn(*mut c_void) -> u32>(obj, 2)(obj);
        }
    }

    pub fn load(path: &std::path::Path) -> Option<Image> {
        unsafe {
            CoInitializeEx(std::ptr::null_mut(), 0x2);
            let mut factory = std::ptr::null_mut();
            if CoCreateInstance(&CLSID_WIC_FACTORY, std::ptr::null_mut(), 1, &IID_WIC_FACTORY, &mut factory) < 0 {
                return None;
            }
            let wpath = crate::win::wide(&path.to_string_lossy());
            let mut dec = std::ptr::null_mut();
            let create: unsafe extern "system" fn(*mut c_void, *const u16, *const Guid, u32, u32, *mut *mut c_void) -> i32 = m(factory, 3);
            let out = if create(factory, wpath.as_ptr(), std::ptr::null(), 0x8000_0000, 0, &mut dec) >= 0 {
                decode(factory, dec)
            } else {
                None
            };
            release(factory);
            out
        }
    }

    /// An image held in memory: the icons built into the DLL.
    pub fn load_bytes(bytes: &[u8]) -> Option<Image> {
        unsafe {
            CoInitializeEx(std::ptr::null_mut(), 0x2);
            let mut factory = std::ptr::null_mut();
            if CoCreateInstance(&CLSID_WIC_FACTORY, std::ptr::null_mut(), 1, &IID_WIC_FACTORY, &mut factory) < 0 {
                return None;
            }
            let mut out = None;
            let mut stream = std::ptr::null_mut();
            // IWICImagingFactory::CreateStream, IWICStream::InitializeFromMemory, CreateDecoderFromStream
            let new_stream: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 = m(factory, 14);
            if new_stream(factory, &mut stream) >= 0 {
                let init: unsafe extern "system" fn(*mut c_void, *const u8, u32) -> i32 = m(stream, 16);
                let from_stream: unsafe extern "system" fn(*mut c_void, *mut c_void, *const Guid, u32, *mut *mut c_void) -> i32 = m(factory, 4);
                let mut dec = std::ptr::null_mut();
                if init(stream, bytes.as_ptr(), bytes.len() as u32) >= 0 && from_stream(factory, stream, std::ptr::null(), 0, &mut dec) >= 0 {
                    out = decode(factory, dec);
                }
                release(stream);
            }
            release(factory);
            out
        }
    }

    /// Frame 0 of a decoder as straight RGBA (the decoder is released).
    unsafe fn decode(factory: *mut c_void, dec: *mut c_void) -> Option<Image> {
        let mut frame = std::ptr::null_mut();
        let get_frame: unsafe extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 = m(dec, 13);
        let mut conv = std::ptr::null_mut();
        let mut out = None;
        if get_frame(dec, 0, &mut frame) >= 0 {
            let new_conv: unsafe extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 = m(factory, 10);
            if new_conv(factory, &mut conv) >= 0 {
                let init: unsafe extern "system" fn(*mut c_void, *mut c_void, *const Guid, u32, *mut c_void, f64, u32) -> i32 = m(conv, 8);
                let (mut w, mut h) = (0u32, 0u32);
                let size: unsafe extern "system" fn(*mut c_void, *mut u32, *mut u32) -> i32 = m(conv, 3);
                if init(conv, frame, &FMT_32BPP_BGRA, 0, std::ptr::null_mut(), 0.0, 0) >= 0
                    && size(conv, &mut w, &mut h) >= 0
                    && w > 0
                    && h > 0
                    && w <= 4096
                    && h <= 4096
                {
                    let mut px = vec![[0u8; 4]; (w * h) as usize];
                    let copy: unsafe extern "system" fn(*mut c_void, *const c_void, u32, u32, *mut u8) -> i32 = m(conv, 7);
                    if copy(conv, std::ptr::null(), w * 4, w * h * 4, px.as_mut_ptr() as *mut u8) >= 0 {
                        for p in &mut px {
                            p.swap(0, 2); // BGRA -> RGBA
                        }
                        out = Some(Image { w: w as usize, h: h as usize, px });
                    }
                }
            }
        }
        release(conv);
        release(frame);
        release(dec);
        out
    }
}

#[cfg(not(windows))]
mod imp {
    use crate::gfx::Image;

    pub fn load(path: &std::path::Path) -> Option<Image> {
        load_bytes(&std::fs::read(path).ok()?)
    }

    pub fn load_bytes(bytes: &[u8]) -> Option<Image> {
        let mut d = png::Decoder::new(std::io::Cursor::new(bytes));
        d.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut r = d.read_info().ok()?;
        let mut buf = vec![0; r.output_buffer_size()];
        let info = r.next_frame(&mut buf).ok()?;
        let (w, h) = (info.width as usize, info.height as usize);
        let ch = info.color_type.samples();
        let px = buf[..w * h * ch]
            .chunks(ch)
            .map(|c| match ch {
                4 => [c[0], c[1], c[2], c[3]],
                3 => [c[0], c[1], c[2], 255],
                2 => [c[0], c[0], c[0], c[1]],
                _ => [c[0], c[0], c[0], 255],
            })
            .collect();
        Some(Image { w, h, px })
    }
}

pub fn load(path: &Path) -> Option<Image> {
    imp::load(path)
}

/// An image held in memory (the icons built into the DLL).
pub fn load_bytes(bytes: &[u8]) -> Option<Image> {
    imp::load_bytes(bytes)
}
