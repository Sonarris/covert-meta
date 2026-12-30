# `covert-meta` — Zero-Copy POSIX `mmap` 2-Adic Metadata Injector & Atomic Batch Renamer

## Architecture (C4 Model: `docs/architecture/workspace.dsl`)
- **`src/mmap_io.rs`:** Zero-copy POSIX `mmap`/`munmap` file mapper for NVMe-speed read inspection without heap duplication.
- **`src/containers.rs`:**
  - **`C2A\x01` (`inject_c2a_metadata`):** Appends isolated `META` TLV payloads after the bit-plane stream without modifying audio bits, preserving exact Odd-Key file-size alignment (`decompose_key_octave(len).key == header.key`).
  - **`RIFF/WAVE` (`inject_riff_ixml_chunk`):** Appends `iXML` chunks at the RIFF tail without shifting PCM `data` sample offsets.
  - **`ID3v2` (`inject_id3v2_txxx`):** Injects `TXXX:2ADIC` frames cleanly.
  - **Fail-Closed `FlacReadOnly` Guard:** Blocks in-place FLAC mutation to prevent `SEEKTABLE` offset drift and Golomb-Rice partition impurity; transcode FLAC to `.c2a` via `covert-audio` first.
- **`src/main.rs` (`batch` & `dfir-verify`):** Runs `mmap` multi-container batch injection with `_rename_journal.json` rollback logging and exports `docs/dfir-reports/LATEST_RESULTS.md`.
