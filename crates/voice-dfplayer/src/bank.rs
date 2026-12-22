//! Which file on the card holds which mood. Shared by the CLI that writes the card and the
//! firmware that plays it, so the two cannot disagree.

use voice_core::Mood;

/// Variants rendered per mood: chatter gets many so it rarely repeats.
pub const fn variants(mood: Mood) -> u8 {
    match mood {
        Mood::Chatter => 16,
        Mood::Boot | Mood::Shutdown => 2,
        _ => 4,
    }
}

/// Seed of variant `v` (0-based) of a mood: the CLI renders these exact phrases.
pub const fn seed(mood: Mood, v: u8) -> u32 {
    (mood.index() as u32) << 8 | v as u32
}

/// Card folder of a mood, 1-based (`01/` holds `Happy`).
pub const fn folder(mood: Mood) -> u8 {
    mood.index() + 1
}

/// Folder and track for a request: variant `seed % variants`, 1-based track.
pub const fn locate(mood: Mood, request_seed: u32) -> (u8, u8) {
    (folder(mood), (request_seed % variants(mood) as u32) as u8 + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_request_lands_on_a_file_that_exists() {
        for m in Mood::ALL {
            for s in 0..100 {
                let (f, t) = locate(m, s * 7919);
                assert_eq!(f, m.index() + 1);
                assert!(t >= 1 && t <= variants(m));
            }
        }
    }
}
