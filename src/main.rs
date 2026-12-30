use covert_meta::containers::{inject_multi_container, ContainerFormat};
use covert_meta::mmap_io::MmapRegion;
use covert_meta::{atomic_rename_c2a, decompose_key_octave};
use std::{env, fs, path::Path};

fn run_dfir_audit(report_path: &Path) {
    let mut wav = b"RIFF\x24\x00\x00\x00WAVEfmt \x10\x00\x00\x00\x01\x00\x01\x00\x80\xbb\x00\x00\x00\x77\x01\x00\x02\x00\x10\x00data\x00\x00\x00\x00".to_vec();
    let rlen = (wav.len() - 8) as u32; wav[4..8].copy_from_slice(&rlen.to_le_bytes());
    let (_, w_out) = inject_multi_container(&wav, b"IART=Sonarris").unwrap();
    let mut flac = vec![0u8; 46]; flac[0..4].copy_from_slice(b"fLaC");
    let flac_blocked = inject_multi_container(&flac, b"IART=Sonarris").is_err();
    let mut c2a = vec![0u8; 64]; c2a[0..4].copy_from_slice(b"C2A\x01"); c2a[4..12].copy_from_slice(&5u64.to_le_bytes()); c2a[12] = 7; c2a[13] = 3; c2a[14] = 2;
    let (_, c_out) = inject_multi_container(&c2a, b"IART=Sonarris;CUSTODY=SHA256").unwrap();
    let key_ok = decompose_key_octave(c_out.len() as u64).key == 5;
    let md = format!("# Covert Meta DFIR Verification Report\n\n| Check | Container | Result |\n|---|---|---|\n| `c2a-meta-tlv-align` | `C2A\\x01` (Key 5, 640 KiHz/40-bit) | **{}** |\n| `riff-ixml-tail-append` | `RIFF/WAVE` (`{} bytes`) | **{}** |\n| `flac-readonly-guard` | `fLaC` (In-Place Mutation Blocked) | **{}** |\n", if key_ok { "PASS" } else { "FAIL" }, w_out.len(), if w_out.windows(4).any(|w| w == b"iXML") { "PASS" } else { "FAIL" }, if flac_blocked { "PASS" } else { "FAIL" });
    let _ = fs::create_dir_all(report_path.parent().unwrap());
    fs::write(report_path, md).expect("write LATEST_RESULTS.md");
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.get(1).map(String::as_str) == Some("dfir-verify") {
        run_dfir_audit(Path::new("docs/dfir-reports/LATEST_RESULTS.md"));
        println!("exported docs/dfir-reports/LATEST_RESULTS.md");
        return;
    }
    if args.len() < 4 || args[1] != "batch" {
        eprintln!("usage: covert-meta <batch <dir> <meta_kv> [title] | dfir-verify>");
        std::process::exit(1);
    }
    let dir = Path::new(&args[2]);
    let mut journal = Vec::new();
    for entry in fs::read_dir(dir).expect("read_dir").flatten() {
        let p = entry.path();
        if let Ok(f) = fs::File::open(&p) {
            if let Ok(map) = MmapRegion::open(&f) {
                if let Ok((fmt, updated)) = inject_multi_container(map.as_slice(), args[3].as_bytes()) {
                    drop(map); drop(f);
                    fs::write(&p, updated).expect("write");
                    let dst = if fmt == ContainerFormat::C2a { atomic_rename_c2a(&p, args.get(4).map(String::as_str).unwrap_or("Master")).unwrap_or(p.clone()) } else { p.clone() };
                    journal.push(format!(r#"{{"from":"{}","to":"{}"}}"#, p.display(), dst.display()));
                }
            }
        }
    }
    let _ = fs::write(dir.join("_rename_journal.json"), format!("[{}]\n", journal.join(",")));
}
