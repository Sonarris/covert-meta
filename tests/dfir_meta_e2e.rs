use covert_meta::{atomic_rename_c2a, decompose_key_octave, inject_c2a_metadata};
use std::fs;

#[test]
fn dfir_e2e_inject_and_atomic_rename_across_all_keys() {
    let dir = std::env::temp_dir().join("covert_meta_dfir_e2e");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for &(key, ro, bo) in &[(1u64, 10u8, 6u8), (3, 8, 4), (5, 7, 3), (7, 7, 3), (9, 6, 2)] {
        let mut raw = vec![0u8; 64];
        raw[0..4].copy_from_slice(b"C2A\x01");
        raw[4..12].copy_from_slice(&key.to_le_bytes());
        raw[12] = ro; raw[13] = bo; raw[14] = 2;
        let injected = inject_c2a_metadata(&raw, b"IART=Sonarris;CUSTODY=SHA256").unwrap();
        assert_eq!(decompose_key_octave(injected.len() as u64).key, key);
        let src = dir.join(format!("raw_k{}.c2a", key));
        fs::write(&src, &injected).unwrap();
        let renamed = atomic_rename_c2a(&src, "Reference Master").unwrap();
        assert!(renamed.exists() && !src.exists());
    }
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dfir_e2e_mmap_containers_and_flac_guard() {
    use covert_meta::containers::{inject_multi_container, ContainerFormat};
    use covert_meta::mmap_io::MmapRegion;
    let mut wav = b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x80\xbb\x00\x00\x00\x77\x01\x00\x02\x00\x10\x00data\x00\x00\x00\x00".to_vec();
    let rlen = (wav.len() - 8) as u32; wav[4..8].copy_from_slice(&rlen.to_le_bytes());
    let (fmt, out_wav) = inject_multi_container(&wav, b"IART=Sonarris").unwrap();
    assert_eq!(fmt, ContainerFormat::RiffWave);
    assert!(out_wav.windows(4).any(|w| w == b"iXML"));
    let mut flac = vec![0u8; 46]; flac[0..4].copy_from_slice(b"fLaC");
    assert!(inject_multi_container(&flac, b"IART=Sonarris").is_err());
    let tmp = std::env::temp_dir().join("mmap_probe.wav");
    fs::write(&tmp, &out_wav).unwrap();
    let f = fs::File::open(&tmp).unwrap();
    assert_eq!(MmapRegion::open(&f).unwrap().as_slice(), out_wav.as_slice());
    let _ = fs::remove_file(&tmp);
}
