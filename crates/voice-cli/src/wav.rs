//! A minimal WAV writer: mono, 16-bit PCM. No dependency needed for 44 bytes of header.

use std::fs;
use std::io;
use std::path::Path;

/// Writes `samples` as a mono 16-bit WAV file, creating parent folders.
pub fn write(path: &Path, sample_rate_hz: u32, samples: &[i16]) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let data_len = (samples.len() * 2) as u32;
    let mut b = Vec::with_capacity(44 + samples.len() * 2);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes()); // PCM
    b.extend_from_slice(&1u16.to_le_bytes()); // mono
    b.extend_from_slice(&sample_rate_hz.to_le_bytes());
    b.extend_from_slice(&(sample_rate_hz * 2).to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        b.extend_from_slice(&s.to_le_bytes());
    }
    fs::write(path, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn header_says_mono_16_bit_and_the_right_length() {
        let dir = std::env::temp_dir().join("olivaw-voice-wav-test");
        let p = dir.join("t.wav");
        write(&p, 22_050, &[0, 1, -1]).ok();
        let b = fs::read(&p).unwrap_or_default();
        assert_eq!(b.len(), 50);
        assert_eq!(&b[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes([b[24], b[25], b[26], b[27]]), 22_050);
        assert_eq!(u32::from_le_bytes([b[40], b[41], b[42], b[43]]), 6);
        fs::remove_dir_all(dir).ok();
    }
}
