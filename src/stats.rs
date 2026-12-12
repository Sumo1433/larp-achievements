// SumoNoir Achievements. Copyright (c) 2026 SumoNoir (github.com/Sumo1433). MIT License, see LICENSE.
//! The game's 100% checklist as it stands right now, read from its stat tables in memory.
//!
//! The game keeps its stats the way its saves store them: name tables of joaat hashes (stat
//! names, qualifiers) and groups of four arrays of one length (name index, qualifier index,
//! owner index, value). Every array sits in a block whose 16-byte header starts with the low
//! half of the header's own address, then the size of what follows (`n * 4 + 8`). The arrays
//! move when they grow and nothing found points at them, so they are looked up by those headers.
//! The checklist is the stat `totalprogressmade`: one row per line, owner 0 (the total), the
//! value the line's share done in percent. Names from NotHGM/gta6-hash-database (MIT).
use std::collections::HashMap;

/// joaat("totalprogressmade")
pub const TOTAL_PROGRESS: u32 = 0xd352_6971;
/// Name tables are read no further than this many entries.
const TABLE_MAX: usize = 8192;

struct Block {
    off: usize,
    data: usize,
    /// Its size, when the header gives one that fits.
    size: Option<usize>,
    n: usize,
}

fn word(m: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([m[at], m[at + 1], m[at + 2], m[at + 3]])
}

fn blocks(m: &[u8], base: u64) -> Vec<Block> {
    let mut out = vec![];
    let mut off = (16 - (base % 16) as usize) % 16;
    while off + 16 <= m.len() {
        if word(m, off) == (base + off as u64) as u32 {
            let size = word(m, off + 4) as usize;
            let data = off + 16;
            if size >= 8 {
                // the big name tables carry something else there: read them up to TABLE_MAX
                let fits = data + size <= m.len();
                let n = if fits { (size - 8) / 4 } else { TABLE_MAX.min((m.len() - data) / 4) };
                out.push(Block { off, data, size: fits.then_some(size), n });
            }
        }
        off += 16;
    }
    out
}

fn entry(m: &[u8], b: &Block, i: usize) -> u32 {
    word(m, b.data + i * 4)
}

/// The checklist from a copy of the memory at `base`: each line's qualifier hash and its share
/// done in percent (qualifier 0 is the whole 100%). `known` are qualifier hashes of the
/// checklist, to tell the qualifier table from the others. `None` when the tables are not there.
pub fn shares(m: &[u8], base: u64, known: &[u32]) -> Option<HashMap<u32, f32>> {
    let bs = blocks(m, base);
    let table = |b: &Block| 0..b.n.min(TABLE_MAX);
    let quals = bs.iter().max_by_key(|b| table(b).filter(|i| known.contains(&entry(m, b, *i))).count())?;
    let mut best: Option<HashMap<u32, f32>> = None;
    for names in &bs {
        let Some(base_idx) = table(names).find(|i| entry(m, names, *i) == TOTAL_PROGRESS) else { continue };
        // groups: four blocks in a row of one size
        for (i, first) in bs.iter().enumerate() {
            let Some(size) = first.size else { continue };
            let mut run = vec![first];
            for b in &bs[i + 1..] {
                let last = run[run.len() - 1];
                if b.off > last.data + size + 0x80 || run.len() == 4 {
                    break;
                }
                if b.size == Some(size) {
                    run.push(b);
                }
            }
            let [name, qual, owner, value] = run[..] else { continue };
            let mut found = HashMap::new();
            for r in 0..first.n {
                if entry(m, name, r) as usize == base_idx && entry(m, owner, r) == 0 {
                    let q = entry(m, qual, r) as usize;
                    let pct = f32::from_bits(entry(m, value, r));
                    if q < quals.n && (0.0..=100.5).contains(&pct) {
                        found.insert(entry(m, quals, q), pct);
                    }
                }
            }
            if found.keys().filter(|q| known.contains(q)).count() >= known.len() / 2 && best.as_ref().is_none_or(|b| found.len() > b.len()) {
                best = Some(found);
            }
        }
    }
    best
}

/// Reading the running game's memory: the stat heap is one private read-write region.
#[cfg(windows)]
pub mod live {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::Mutex;

    static BUSY: AtomicBool = AtomicBool::new(false);
    /// Where the tables were last found, to look there first.
    static LAST: AtomicUsize = AtomicUsize::new(0);
    static RESULT: Mutex<Option<HashMap<u32, f32>>> = Mutex::new(None);

    /// Private read-write regions of 1 to 128 MB: where the game keeps its heaps.
    fn regions() -> Vec<(usize, usize)> {
        let mut out = vec![];
        let mut m = crate::win::MEMORY_BASIC_INFORMATION::default();
        let mut a = 0x10000usize;
        while unsafe { crate::win::VirtualQuery(a as *const _, &mut m, std::mem::size_of_val(&m)) } != 0 && m.region_size > 0 {
            if m.state == 0x1000 && m.kind == 0x20000 && m.protect == 4 && (1 << 20..=128 << 20).contains(&m.region_size) {
                out.push((m.base, m.region_size));
            }
            a = m.base + m.region_size;
        }
        out
    }

    fn find(known: &[u32]) -> Option<HashMap<u32, f32>> {
        let last = LAST.load(Ordering::Relaxed);
        let mut all = regions();
        all.sort_by_key(|r| r.0 != last);
        let needle = TOTAL_PROGRESS.to_le_bytes();
        for (base, size) in all {
            let Some(m) = crate::win::read_memory(base, size) else { continue };
            if !m.as_chunks::<4>().0.contains(&needle) {
                continue;
            }
            if let Some(s) = shares(&m, base as u64, known) {
                LAST.store(base, Ordering::Relaxed);
                return Some(s);
            }
        }
        None
    }

    /// Reads the checklist again in the background; `take` hands it over when it is done.
    pub fn request(known: &'static [u32]) {
        if BUSY.swap(true, Ordering::AcqRel) {
            return;
        }
        std::thread::spawn(move || {
            let s = find(known);
            *RESULT.lock().unwrap_or_else(|e| e.into_inner()) = Some(s.unwrap_or_default());
            BUSY.store(false, Ordering::Release);
        });
    }

    /// The last reading, once, when a new one is ready (empty when the tables were not found).
    pub fn take() -> Option<HashMap<u32, f32>> {
        RESULT.lock().unwrap_or_else(|e| e.into_inner()).take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A block at `at` with its header, in a buffer that starts at address `base`.
    fn put(m: &mut Vec<u8>, base: u64, at: usize, words: &[u32]) {
        let end = at + 16 + words.len() * 4;
        if m.len() < end + 16 {
            m.resize(end + 16, 0);
        }
        m[at..at + 4].copy_from_slice(&((base + at as u64) as u32).to_le_bytes());
        m[at + 4..at + 8].copy_from_slice(&((words.len() * 4 + 8) as u32).to_le_bytes());
        for (i, w) in words.iter().enumerate() {
            m[at + 16 + i * 4..at + 20 + i * 4].copy_from_slice(&w.to_le_bytes());
        }
    }

    #[test]
    fn reads_the_checklist_rows() {
        let base = 0x2_5500_0000u64;
        let (stunts, animals, other) = (0x0a1a_8fe7u32, 0xe759_c3f0u32, 0x1234_5678u32);
        let mut m = vec![];
        put(&mut m, base, 0x100, &[0xdead_beef, TOTAL_PROGRESS, 0x1111_1111]);
        put(&mut m, base, 0x200, &[0, stunts, animals, other]);
        // rows: (total, stunts, Lucia), (total, stunts, all), (other stat, animals, all), (total, animals, all)
        let rows = 4;
        let col = 0x300;
        let stride = (16 + rows * 4 + 0xf) & !0xf;
        put(&mut m, base, col, &[1, 1, 2, 1]);
        put(&mut m, base, col + stride, &[1, 1, 2, 2]);
        put(&mut m, base, col + 2 * stride, &[1, 0, 0, 0]);
        put(&mut m, base, col + 3 * stride, &[9.0f32.to_bits(), 2.0f32.to_bits(), 50.0f32.to_bits(), 8.0f32.to_bits()]);
        let s = shares(&m, base, &[stunts, animals]).unwrap();
        assert_eq!(s.get(&stunts), Some(&2.0));
        assert_eq!(s.get(&animals), Some(&8.0));
        assert_eq!(s.len(), 2);
        // the same bytes at another address are not a table
        assert!(shares(&m, base + 0x10, &[stunts, animals]).is_none());
    }
}
