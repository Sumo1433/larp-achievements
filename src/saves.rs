//! What the 100% tab shows: the game's completion, read from the open header of its newest
//! story save (no decryption: the header is plain), and counters from the achievements.
//!
//! Header layout and checksum as found by GTA VI Save Tools (Twiggy4K, MIT): "ASAV", the save's
//! title as UTF-16 at 0x28, completion as a float at 0x158, a checksum of the header at 0x160.
use crate::pack::Pack;
use crate::progress::Progress;
use crate::ui::Goal;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

const HEADER: usize = 0x170;
const CHECKSUM: usize = 0x160;

fn checksum(h: &[u8]) -> u32 {
    let mut x: u32 = 0x4bf6_72ed;
    for (i, b) in h[..HEADER].iter().enumerate() {
        let b = if (CHECKSUM..CHECKSUM + 4).contains(&i) { 0 } else { *b as i8 as i32 as u32 };
        x = x.wrapping_add(b);
        x = x.wrapping_add(x << 10);
        x ^= x >> 6;
    }
    x = x.wrapping_add(x << 3);
    x ^= x >> 11;
    x.wrapping_add(x << 15)
}

/// Completion and title from a story save's first bytes, when they are a whole, valid header.
pub fn read_header(b: &[u8]) -> Option<(f32, String)> {
    if b.len() < HEADER || &b[..4] != b"ASAV" {
        return None;
    }
    if u32::from_le_bytes(b[CHECKSUM..CHECKSUM + 4].try_into().ok()?) != checksum(b) {
        return None;
    }
    let pct = f32::from_le_bytes(b[0x158..0x15c].try_into().ok()?);
    if !(0.0..=100.0).contains(&pct) {
        return None;
    }
    let words: Vec<u16> = b[0x28..0x128].chunks(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|w| *w != 0).collect();
    Some((pct, String::from_utf16_lossy(&words)))
}

/// The newest story save under the given `saves` folders: completion, title, when written.
/// Layout: `saves\<user>\<id>\SARC<n>~<hash>\v<version>\0`.
pub fn newest(roots: &[PathBuf]) -> Option<(f32, String, SystemTime)> {
    let kids = |p: &Path| -> Vec<PathBuf> { std::fs::read_dir(p).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect() };
    let mut best: Option<(SystemTime, PathBuf)> = None;
    for root in roots {
        for slot in kids(root).iter().flat_map(|u| kids(u)).flat_map(|i| kids(&i)) {
            if !slot.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.starts_with("SARC")) {
                continue;
            }
            let version = |p: &PathBuf| p.file_name().and_then(|n| n.to_str()).and_then(|n| n.strip_prefix('v')).and_then(|v| v.parse::<u64>().ok());
            let Some(v) = kids(&slot).into_iter().filter(|p| version(p).is_some()).max_by_key(|p| version(p)) else { continue };
            let file = v.join("0");
            let Ok(t) = std::fs::metadata(&file).and_then(|m| m.modified()) else { continue };
            if best.as_ref().is_none_or(|(bt, _)| t > *bt) {
                best = Some((t, file));
            }
        }
    }
    let (t, file) = best?;
    let mut head = vec![0u8; HEADER];
    use std::io::Read;
    std::fs::File::open(&file).ok()?.read_exact(&mut head).ok()?;
    let (pct, title) = read_header(&head)?;
    Some((pct, title, t))
}

/// Achievements that count something, and how much: (id, goal, in dollars).
const GOALS: [(u32, u32, bool); 11] = [
    (14, 250, false),
    (18, 20, false),
    (24, 8, false),
    (29, 3, false),
    (30, 100, false),
    (31, 50, false),
    (34, 100, false),
    (39, 5, false),
    (54, 10, false),
    (51, 250_000, true),
    (52, 100_000, true),
];

/// The counters: the game reports each achievement's share done, so the count is that share of
/// its goal (and stops at the goal).
pub fn goals(pack: &Pack, p: &Progress, name: impl Fn(u32) -> String) -> Vec<Goal> {
    GOALS
        .iter()
        .filter(|(id, _, _)| pack.ids.is_empty() || pack.ids.contains(id))
        .map(|&(id, need, money)| {
            let pct = p.get(id).pct.min(100);
            Goal { id, name: name(id), have: (need as u64 * pct as u64 / 100) as u32, need, money }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_header() {
        let mut h = vec![0u8; HEADER + 16];
        h[..4].copy_from_slice(b"ASAV");
        h[4] = 2;
        for (i, w) in "Save".encode_utf16().enumerate() {
            h[0x28 + i * 2..0x2a + i * 2].copy_from_slice(&w.to_le_bytes());
        }
        h[0x158..0x15c].copy_from_slice(&56.43f32.to_le_bytes());
        let c = checksum(&h);
        h[CHECKSUM..CHECKSUM + 4].copy_from_slice(&c.to_le_bytes());
        assert_eq!(read_header(&h), Some((56.43, "Save".to_string())));
        h[0x30] ^= 1;
        assert_eq!(read_header(&h), None);
        assert_eq!(read_header(b"ASAV"), None);
    }

    #[test]
    fn counts_from_the_share() {
        let mut p = Progress::new();
        p.apply(14, 36, 0);
        p.apply(51, 100, 0);
        let g = goals(&Pack::default(), &p, |id| format!("#{id}"));
        let stunts = g.iter().find(|g| g.id == 14).unwrap();
        assert_eq!((stunts.have, stunts.need), (90, 250));
        let money = g.iter().find(|g| g.id == 51).unwrap();
        assert!(money.money && money.have == 250_000);
    }
}
