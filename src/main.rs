use covert_meta::{atomic_rename_c2a, inject_c2a_metadata};
use std::{env, fs, path::Path};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 4 || args[1] != "batch" {
        eprintln!("usage: covert-meta batch <dir> <meta_kv> [title_prefix]");
        std::process::exit(1);
    }
    let dir = Path::new(&args[2]);
    let meta = args[3].as_bytes();
    let title = args.get(4).map(String::as_str).unwrap_or("Master");
    let mut journal = Vec::new();
    for entry in fs::read_dir(dir).expect("read_dir").flatten() {
        let p = entry.path();
        if p.extension().and_then(|e| e.to_str()) == Some("c2a") {
            let raw = fs::read(&p).expect("read c2a");
            if let Some(updated) = inject_c2a_metadata(&raw, meta) {
                fs::write(&p, updated).expect("write c2a");
                let dst = atomic_rename_c2a(&p, title).expect("rename c2a");
                journal.push(format!(r#"{{"from":"{}","to":"{}"}}"#, p.display(), dst.display()));
            }
        }
    }
    let _ = fs::write(dir.join("_rename_journal.json"), format!("[{}]\n", journal.join(",")));
    println!("processed {} .c2a files", journal.len());
}
