workspace "Covert Meta 2-Adic Metadata & Batch Rename Engine" "Zero-copy C2A\x01/RIFF metadata injector and deterministic 2-adic batch renamer" {
    model {
        engineer = person "Mastering / DFIR Engineer"
        meta = softwareSystem "Covert Meta" {
            codec = container "c2a-meta-engine" "Isolated META TLV injector preserving pure int64 audio bits and Odd-Key file-size alignment" "Rust std"
            renamer = container "atomic-batch-renamer" "Deterministic KeyXX_RateKiHz_Bitsbit_ch_Title.c2a renamer" "Rust std"
        }
        engineer -> meta "Injects metadata & batch-renames .c2a masters"
    }
}
