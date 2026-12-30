# `covert-meta` :: Zero-Copy POSIX `mmap` & Fail-Closed DFIR Architecture

## 1. Memory-Mapped I/O & Non-Destructive Chunk Injection
- **POSIX `mmap` Reader (`src/mmap_io.rs`):** Maps files read-only (`PROT_READ`, `MAP_PRIVATE`) via raw `mmap`/`munmap` syscalls with RAII `Drop` cleanup, inspecting headers and chunk boundaries without heap duplication.
- **Container Injectors (`src/containers.rs`):**
  - **`C2A\x01` (`inject_c2a_metadata`):** Writes `META` TLV bytes strictly after the compressed bit-plane stream (`64 + PayloadBytes`), updates header offset `48..52`, and zero-pads the tail so `decompose_key_octave(len).key == header.key`.
  - **`RIFF/WAVE` (`inject_riff_ixml_chunk`):** Strips any stale `iXML` chunk and appends a new word-aligned `iXML` chunk after `data`, keeping all PCM sample offsets invariant.
  - **`ID3v2` (`inject_id3v2_txxx`):** Emits syncsafe ID3v2.4 `TXXX:2ADIC` frames cleanly ahead of MP3 audio frames.
  - **Fail-Closed `FlacReadOnly` Policy:** Blocks in-place `fLaC` metadata mutation so `SEEKTABLE` frame offsets never drift and Golomb-Rice streams are never re-packed; convert FLAC sources to `.c2a` via `covert-audio` first.

## 2. Atomic Batch Renaming & DFIR Audit (`src/main.rs`)
- `covert-meta batch <dir> <meta_kv> [title]` writes reversible `_rename_journal.json` records and renames `.c2a` files atomically to `KeyXX_<RateKiHz>KiHz_<Bits>bit_<ch>_<Title>.c2a`.
- `make dfir-audit` executes `covert-meta dfir-verify` and exports `docs/dfir-reports/LATEST_RESULTS.md`.
