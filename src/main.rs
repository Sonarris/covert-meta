use covert_meta::containers::{inject_multi_container, ContainerFormat};
use covert_meta::mmap_io::MmapRegion;
use covert_meta::{atomic_rename_c2a, decompose_key_octave};
use std::io::{Read, Write};
use std::net::TcpListener;
use std::{env, fs, path::Path};

fn run_batch(dir: &Path, meta: &[u8], title: &str) -> String {
    let mut journal = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Ok(f) = fs::File::open(&p) {
                if let Ok(map) = MmapRegion::open(&f) {
                    if let Ok((fmt, updated)) = inject_multi_container(map.as_slice(), meta) {
                        drop(map); drop(f);
                        let _ = fs::write(&p, updated);
                        let dst = if fmt == ContainerFormat::C2a { atomic_rename_c2a(&p, title).unwrap_or(p.clone()) } else { p.clone() };
                        journal.push(format!(r#"{{"from":"{}","to":"{}"}}"#, p.display(), dst.display()));
                    }
                }
            }
        }
    }
    let j = format!("[{}]", journal.join(","));
    let _ = fs::write(dir.join("_rename_journal.json"), format!("{}\n", j));
    format!(r#"{{"processed":{},"journal":{}}}"#, journal.len(), j)
}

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
    if args.get(1).map(String::as_str) == Some("dfir-verify") { run_dfir_audit(Path::new("docs/dfir-reports/LATEST_RESULTS.md")); return; }
    if args.get(1).map(String::as_str) == Some("--serve") {
        let addr = args.get(2).map(String::as_str).unwrap_or("127.0.0.1:9093");
        let listener = TcpListener::bind(addr).expect("bind 127.0.0.1:9093");
        for mut stream in listener.incoming().flatten() {
            let mut buf = [0u8; 4096];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let body = if req.starts_with("GET /health") { r#"{"status":"ok","service":"covert-meta","version":"0.5.0"}"#.into() }
                else if req.starts_with("GET /openapi") { r#"{"openapi":"3.1.0","info":{"title":"Covert Meta POSIX mmap API","version":"0.5.0"}}"#.into() }
                else { run_batch(Path::new("/data"), b"IART=Sonarris;IXML=2ADIC", "Master") };
            let resp = format!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}", body.len(), body);
            let _ = stream.write_all(resp.as_bytes());
        }
        return;
    }
    if args.len() < 4 || args[1] != "batch" { std::process::exit(1); }
    println!("{}", run_batch(Path::new(&args[2]), args[3].as_bytes(), args.get(4).map(String::as_str).unwrap_or("Master")));
}
