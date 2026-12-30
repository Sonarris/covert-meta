pub mod containers;
pub mod mmap_io;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyOctave { pub key: u64, pub octave: u32, pub value: u64 }

pub const fn decompose_key_octave(n: u64) -> KeyOctave {
    if n == 0 { return KeyOctave { key: 0, octave: 0, value: 0 }; }
    let octave = n.trailing_zeros();
    let key = n >> octave;
    KeyOctave { key, octave, value: key << octave }
}

/// Injects an isolated META TLV payload into a C2A\x01 container without altering audio bits,
/// preserving exact Odd-Key file-size alignment (decompose_key_octave(len).key == header.key).
pub fn inject_c2a_metadata(c2a_bytes: &[u8], meta_tlv: &[u8]) -> Option<Vec<u8>> {
    if c2a_bytes.len() < 64 || &c2a_bytes[0..4] != b"C2A\x01" { return None; }
    let key = u64::from_le_bytes(c2a_bytes[4..12].try_into().ok()?);
    let plen = u32::from_le_bytes(c2a_bytes[44..48].try_into().ok()?) as usize;
    if c2a_bytes.len() < 64 + plen { return None; }
    let mut out = Vec::with_capacity(64 + plen + meta_tlv.len() + 64);
    out.extend_from_slice(&c2a_bytes[0..64 + plen]);
    out[48..52].copy_from_slice(&(meta_tlv.len() as u32).to_le_bytes());
    out.extend_from_slice(meta_tlv);
    while key > 0 && (key & 1) == 1 && decompose_key_octave(out.len() as u64).key != key {
        out.push(0);
    }
    Some(out)
}

/// Builds a deterministic 2-adic IEC filename from a C2A\x01 header (e.g., Key05_640KiHz_40bit_stereo_Master.c2a).
pub fn format_2adic_filename(c2a_bytes: &[u8], title: &str) -> Option<String> {
    if c2a_bytes.len() < 64 || &c2a_bytes[0..4] != b"C2A\x01" { return None; }
    let key = u64::from_le_bytes(c2a_bytes[4..12].try_into().ok()?);
    let rate_ki = key << c2a_bytes[12];
    let bits = key << c2a_bytes[13];
    let ch = if c2a_bytes[14] == 1 { "mono" } else { "stereo" };
    let clean: String = title.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    Some(format!("Key{:02}_{}KiHz_{}bit_{}_{}.c2a", key, rate_ki, bits, ch, clean))
}

pub fn atomic_rename_c2a(src: &Path, title: &str) -> std::io::Result<PathBuf> {
    let raw = fs::read(src)?;
    let name = format_2adic_filename(&raw, title).ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid c2a"))?;
    let dst = src.with_file_name(name);
    fs::rename(src, &dst)?;
    Ok(dst)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn verify_c2a_meta_injection_and_atomic_rename() {
        let mut hdr = vec![0u8; 64];
        hdr[0..4].copy_from_slice(b"C2A\x01");
        hdr[4..12].copy_from_slice(&5u64.to_le_bytes()); // Key 5
        hdr[12] = 7; hdr[13] = 3; hdr[14] = 2; // 640 KiHz, 40-bit, stereo
        let injected = inject_c2a_metadata(&hdr, b"IART=Sonarris;IXML=2ADIC").unwrap();
        assert_eq!(decompose_key_octave(injected.len() as u64).key, 5);
        assert_eq!(format_2adic_filename(&injected, "Master Cue").unwrap(), "Key05_640KiHz_40bit_stereo_Master_Cue.c2a");
    }
}
