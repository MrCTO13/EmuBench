# Rust headless worker status

Copyright Mr.CTO

**Opt-in candidate.** The Rust worker speaks the same EB3 protocol as the C worker in `emubench/native/worker.c`, which stays the default. Nothing in the score engine, profiles, reference ladder or publication rules changes when the Rust worker is used; the worker hash still identifies which build measured a run.

## Parity with the C worker

- **Protocol tests:** `cargo test` builds an original synthetic libretro core and checks the EB3 fields, pitch-padding exclusion, scene capture, deterministic saved-state repeats, rejection of frozen, missing, duplicate or silent frames, and the shared `fcntl` measurement lock. With `EMUBENCH_REFERENCE_WORKER` set, it also compares headers and framebuffer bytes with the C worker. Clippy runs with `-D warnings`.
- **Real Carter replays (x86-64 Linux):** at a fixed sample phase, all six Carter scenes (mGBA 0.10.5 and Snes9x, easy/normal/hard) produce the same picture signature, the same sampled changes and audio samples per loop, and byte-identical start/end checkpoints from both workers.
- **Pink (RG35XX SP, H700), 2026-12-01:** the unchanged desktop app (C worker) and the headless CLI (Rust worker) ran the six scenes on the same device with the same ROMs, cores and settings. All 12 results passed the 3-pass gate (10 s windows, 3% spread), and every console speed agreed within 1%:

| Scene | C worker × speed | Rust worker × speed | Difference |
| --- | ---: | ---: | ---: |
| GBA easy | 2.4992 | 2.4916 | 0.31% |
| GBA normal | 2.3945 | 2.3864 | 0.34% |
| GBA hard | 2.3051 | 2.3134 | 0.36% |
| SNES easy | 2.9723 | 2.9874 | 0.51% |
| SNES normal | 3.0702 | 3.0802 | 0.33% |
| SNES hard | 3.0323 | 3.0386 | 0.21% |

SNES used the pinned reference Snes9x build and scored 1003 (C) and 1007 (Rust) against the published reference of 1000. GBA ran the official ARM64 mGBA core, which is not the pinned reference binary, so no GBA or full-suite device score was produced from this run.

## Builds

| Target | Build | Execution |
| --- | --- | --- |
| Linux ARM64 (glibc 2.28) | executable, shared and static library | Pink, results above |
| macOS ARM64 | executable and libraries | protocol tests and Carter replays |
| Android ARM64 (API 23) | executable, shared and static library, 16 KiB page alignment | protocol tests on an API 36 emulator |
| iOS ARM64 device | static and dynamic library (`@rpath/libemubench_headless.dylib`) | not run on a phone |
| iOS ARM64 simulator | static and dynamic library | protocol tests in the simulator |

Mobile builds prove the libraries link and run the protocol; no physical phone was used, and a 16 KiB-page Android device is untested. Build commands are in `README.md`.

## Open

- Use the Rust worker by default only after it has its own CI coverage on every desktop platform.
- The GBA reference pin must be a binary that anyone can obtain, so the GBA scenes can be reproduced on other devices.
