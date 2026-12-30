use crate::inject_c2a_metadata;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContainerFormat { C2a, RiffWave, FlacReadOnly, Id3Mp3 }

pub fn detect_format(data: &[u8]) -> Option<ContainerFormat> {
    if data.len() >= 64 && &data[0..4] == b"C2A\x01" { Some(ContainerFormat::C2a) }
    else if data.len() >= 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WAVE" { Some(ContainerFormat::RiffWave) }
    else if data.len() >= 42 && &data[0..4] == b"fLaC" { Some(ContainerFormat::FlacReadOnly) }
    else if data.len() >= 10 && &data[0..3] == b"ID3" { Some(ContainerFormat::Id3Mp3) }
    else { None }
}

/// Injects metadata without shifting audio frame offsets in .c2a or RIFF/WAVE.
/// Rejects in-place FLAC mutation (FlacReadOnly) to prevent SEEKTABLE offset drift & Rice impurity.
pub fn inject_multi_container(data: &[u8], meta_kv: &[u8]) -> Result<(ContainerFormat, Vec<u8>), &'static str> {
    match detect_format(data).ok_or("unknown container magic")? {
        ContainerFormat::C2a => inject_c2a_metadata(data, meta_kv).map(|v| (ContainerFormat::C2a, v)).ok_or("invalid C2A header"),
        ContainerFormat::RiffWave => inject_riff_ixml_chunk(data, meta_kv).map(|v| (ContainerFormat::RiffWave, v)).ok_or("invalid RIFF chunk"),
        ContainerFormat::Id3Mp3 => inject_id3v2_txxx(data, meta_kv).map(|v| (ContainerFormat::Id3Mp3, v)).ok_or("invalid ID3v2 tag"),
        ContainerFormat::FlacReadOnly => Err("FLAC in-place mutation blocked by 2-adic purity policy: transcode to .c2a first"),
    }
}

pub fn inject_riff_ixml_chunk(data: &[u8], meta_kv: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 12 || &data[0..4] != b"RIFF" || &data[8..12] != b"WAVE" { return None; }
    let mut out = Vec::with_capacity(data.len() + meta_kv.len() + 16);
    out.extend_from_slice(&data[0..12]);
    let mut pos = 12usize;
    while pos + 8 <= data.len() {
        let id = &data[pos..pos + 4];
        let sz = u32::from_le_bytes(data[pos + 4..pos + 8].try_into().ok()?) as usize;
        let padded = sz + (sz & 1);
        if pos + 8 + padded > data.len() { return None; }
        if id != b"iXML" { out.extend_from_slice(&data[pos..pos + 8 + padded]); }
        pos += 8 + padded;
    }
    out.extend_from_slice(b"iXML");
    out.extend_from_slice(&(meta_kv.len() as u32).to_le_bytes());
    out.extend_from_slice(meta_kv);
    if (meta_kv.len() & 1) == 1 { out.push(0); }
    let riff_sz = (out.len() - 8) as u32;
    out[4..8].copy_from_slice(&riff_sz.to_le_bytes());
    Some(out)
}

pub fn inject_id3v2_txxx(data: &[u8], meta_kv: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 10 || &data[0..3] != b"ID3" { return None; }
    let old_sz = (((data[6] & 0x7F) as usize) << 21) | (((data[7] & 0x7F) as usize) << 14) | (((data[8] & 0x7F) as usize) << 7) | ((data[9] & 0x7F) as usize);
    if 10 + old_sz > data.len() { return None; }
    let fsz = (1 + 6 + meta_kv.len()) as u32;
    let mut frame = Vec::with_capacity(16 + meta_kv.len());
    frame.extend_from_slice(b"TXXX");
    frame.extend_from_slice(&[(fsz >> 21) as u8 & 0x7F, (fsz >> 14) as u8 & 0x7F, (fsz >> 7) as u8 & 0x7F, fsz as u8 & 0x7F, 0, 0, 3]);
    frame.extend_from_slice(b"2ADIC\0");
    frame.extend_from_slice(meta_kv);
    let nsz = frame.len();
    let mut out = Vec::with_capacity(10 + nsz + (data.len() - 10 - old_sz));
    out.extend_from_slice(&[b'I', b'D', b'3', 4, 0, 0, (nsz >> 21) as u8 & 0x7F, (nsz >> 14) as u8 & 0x7F, (nsz >> 7) as u8 & 0x7F, nsz as u8 & 0x7F]);
    out.extend_from_slice(&frame);
    out.extend_from_slice(&data[10 + old_sz..]);
    Some(out)
}
