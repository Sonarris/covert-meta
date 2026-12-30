workspace "Covert Meta 2-Adic POSIX mmap Metadata & Batch Rename Engine" "Zero-copy mmap multi-container injector with fail-closed FLAC guard and deterministic 2-adic batch renamer" {
    model {
        engineer = person "Mastering / DFIR Engineer"
        meta = softwareSystem "Covert Meta" {
            mmap = container "mmap-io" "Zero-copy POSIX mmap/munmap file mapper" "Rust std libc"
            containers = container "multi-container-codec" "Tail-appended C2A\x01 META TLV, RIFF iXML, ID3v2 TXXX, and fail-closed FlacReadOnly guard" "Rust std"
            renamer = container "atomic-batch-renamer" "Deterministic KeyXX_RateKiHz_Bitsbit_ch_Title.c2a renamer with rollback journal" "Rust std"
            mmap -> containers "Zero-copy slice inspection & injection"
            containers -> renamer "Passes verified odd-key-aligned artifacts"
        }
        engineer -> meta "Runs covert-meta batch & DFIR verification"
    }
}
