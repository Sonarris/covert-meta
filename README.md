# `covert-meta` — Zero-Copy 2-Adic `.c2a` Metadata Injector & Atomic Batch Renamer

## Architecture (C4 Model: `docs/architecture/workspace.dsl`)
- **`inject_c2a_metadata`:** Appends isolated `META` TLV payloads (`bext`, `iXML`, `LIST-INFO`, Ed25519 custody tags) after the compressed bit-plane stream without touching a single audio bit, preserving exact Odd-Key file-size alignment (`decompose_key_octave(len).key == header.key`).
- **`atomic_rename_c2a`:** Deterministically renames `.c2a` masters into canonical `KeyXX_<RateKiHz>KiHz_<Bits>bit_<ch>_<Title>.c2a` filenames with atomic `fs::rename`.

## Verification (`make test`)
Runs unit & end-to-end file-system DFIR tests verifying metadata isolation, Odd-Key file-size alignment across Keys `1, 3, 5, 7, 9`, and atomic batch renaming.
