# swift

Swift is a closed-source Rocket League item spawner for Windows.  
This repository hosts the open Rust components the loader links against,
and publishes prepatched game packages used by the loader.

## Layout

- `swift_core/` — Rust static library linked into the Swift loader.
  Contains the PsyNet MITM proxy and the item spawner. Builds with
  `cargo build --release`. See [`swift_core/BUILD.md`](swift_core/BUILD.md).

## Releases

- `rlim-manifest-current` — the manifest + prepatched UPKs the loader
  downloads for the current Rocket League build.

The C++ loader itself (menu, Discord auth, local HTTP spawn bridge, update
pipeline) is proprietary and stays out of this repository.
