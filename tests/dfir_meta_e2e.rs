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
