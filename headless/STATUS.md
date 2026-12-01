# Rust headless EmuBench status

Copyright Mr.CTO

**BLOCKED.** Pink's outside reservation prevented the paired EmuBench score test from 20:39 UTC through the checkpoint at `2026-12-01T21:39:04Z`. The source is based on EmuBench main `1b72b039769530d8a09602e910bb2a6a1fc61b2d`.

## Source

New implementation and test core are Rust. Existing C reference, Python score engine, profiles, score references and GUI are unchanged. Rust exposes the existing EB3 protocol and optional mobile C ABI. No emulator implementation, ROM, BIOS, forbidden arcade source or OpenH264 dependency is included. The original `/Users/max/Dev/EmuBench` checkout is unchanged.

The worker source was frozen at `5402b23f656e989939234203957c361532a1a446`. Build follow-up `e7964c99c55d296d118998f555d5fda486d88b65` adds Android ARM64 page alignment and the iOS dynamic library's relocatable install name. It makes no timing or score changes.

## Host evidence

- Rust macOS ARM64 release executable and libraries build.
- Protocol checks: 1/1 parameter test and 4/4 integration tests pass, including reference-worker EB3/checkpoint parity, deterministic restored repeats, invalid framebuffer/audio rejection and a real cross-process `fcntl` lock.
- Clippy all targets: zero warnings with `-D warnings`.
- Unchanged score calculation/field tests:14/14 pass. Existing engine selected the temporarily packaged Rust executable and accepted EB3 plus the real Carter hard-scene checkpoint check; the temporary binary was removed afterward.
- All 3 Cartervania routes matched their two pinned scene images. The Rust and unchanged native workers produced identical nine-field EB3 headers on each 180-frame route, including the sampled picture signature, audio sample count, sample phase and checkpoint count.
- Cartervania also passed all 3 routes through the 10-second restored-state path with both workers on the same Mac. All six restored runs matched the single-pass picture signatures and exact start/end files. The private `GBA-RESTORED-REPLAY.json` contains these results.
- Actual original Super Carter Bros. 3 gameplay: all 3 routes passed all published start/end checks using the existing CartsSNES release source pin `888033dfbc1ff071ee61cb4f855470819135b825`. The Rust and unchanged native workers produced identical nine-field EB3 headers on the 180-frame runs. The six additional restored-state passes reached at least 10 timed seconds, matched their one-pass video signatures and ended with identical raw checkpoint files. The 12 runs and three 256×224 game captures are recorded in the private `SNES-REPLAY.json` and `snes-carter-{easy,normal,hard}.png`. The hard capture was visually checked.
- Actual gameplay screenshots: private `/Volumes/VMs/Dev/carts-codex-coordinator-evidence/emubench-headless-01/carter-{easy,normal,hard}.png`. `carter-hard.png` was visually inspected. These are native core framebuffers from original Cartervania, not generated pictures.
- Private receipt: `COORDINATOR-VERIFICATION.json` beside the screenshots. Core is pinned mGBA0.10.5, source `26b7884bc25a5933960f3cdcd98bac1ae14d42e2`, locally built core SHA256 `e09c3416461dbc2fcb488eb1554ac8a33f49f67a0cdcc5c682f692ac303a58c0`.

Exact host protocol reproduction from this checkout:

```sh
nice -n 19 cc -O3 emubench/native/worker.c -o "$PRIVATE_SCRATCH/emubench-worker-reference"
CARGO_TARGET_DIR="$PRIVATE_SCRATCH/target" CARGO_BUILD_JOBS=1 \
EMUBENCH_REFERENCE_WORKER="$PRIVATE_SCRATCH/emubench-worker-reference" \
  nice -n 19 cargo test --offline --locked --manifest-path headless/Cargo.toml -- --test-threads=1
```

The private helper runs the pinned Carter routes and records binary, core and input hashes without uploading results. Host timings are diagnostic. The paired Pink scores remain unavailable.

For the SNES evidence, export only `snes` and `libretro` from the exact local CartsSNES source pin into a private `SNES_EXPORT` and run `nice -n 19 make -C "$SNES_EXPORT/libretro" -j 2 VERSION=888033dfbc1f host`. From the EmuBench checkout, run the private helper below with the project's existing Python dependencies. For GBA, use `--console gba` with the pinned Cartervania and locally built mGBA 0.10.5. Both receipts record ROM, core and worker hashes. The restored passes exercise the 10-second host repeat path. Pink remains a separate score gate.

```sh
PYTHONPATH="$PWD" PYTHONDONTWRITEBYTECODE=1 nice -n 19 "$QA_PYTHON" \
  "$PRIVATE_EVIDENCE/carter-replay-qa.py" "$CARTER_SNES" \
  "$SNES_EXPORT/build/cartssnes_libretro.dylib" "$NATIVE_WORKER" "$RUST_WORKER" \
  "$PRIVATE_SCRATCH" "$PRIVATE_RESULTS"
```

## Build, installation and hardware

| Target | Build | Installation / execution |
| --- | --- | --- |
| macOS ARM64 | release executable and libraries PASS | Protocol fixture and real Carter gameplay executed privately, no game window/audio |
| Android ARM64 API 23 | release executable, shared/static library PASS | API 36 ARM64 emulator passed 3/3 protocol runs via executable, shared library and static library |
| iOS ARM64 device | release static/dynamic library PASS | Not installed or executed on an iPhone |
| iOS ARM64 simulator | release static/dynamic library PASS | iOS 27.0 ARM64 simulator passed 2/2 protocol runs via dynamic and static library |
| Pink H700 | ARM64 Linux glibc2.28 release executable and libraries PASS; paired run pending | External device claim respected; no Codex device job started |

Exact mobile build commands are in README.md. Artifact architecture and the exported `emubench_headless_run` symbol were inspected. Build success establishes neither mobile runtime compatibility nor score agreement.

The final private `FINAL-BUILD-VERIFICATION.json` records 10 artifacts, including both Linux ARM64 workers. The Rust ELF's highest required glibc symbol version is 2.28. The unchanged C worker's highest is 2.17. The private `PINK-PAIR.md` records how to re-create the two workers and compare the existing app and CLI using the pinned score inputs.

All five final mobile runs used `headless/tests/support/core.rs` and the same authored 100-frame fixture. The nine EB3 header fields matched. The start and end checkpoint files had matching SHA-256 digests across all five executions. The mobile library hosts also checked rejection of an invalid argument count.

- Both Android ELF outputs have four 16 KiB-aligned LOAD segments and 16 KiB-aligned RELRO ends. The prior binaries had 4 KiB LOAD alignment. The three runtime tests used the rebuilt outputs on an API 36 emulator with 4 KiB pages. Runtime on a 16 KiB-page Android system remains untested.
- Both iOS dylibs use `@rpath/libemubench_headless.dylib`. The simulator's shared host ran from a relocated bundle. Darwin chose the shared library in the first purported static test. The corrected host had only the archive on its link path, defined the exported symbol, carried no worker dylib dependency and passed. The installed iOS 27.0 simulator runtime supported the selected iPhone 17 Pro type.
- No physical mobile device was used. The private runtime receipt, alignment receipt and commands are under `emubench-headless-01/mobile-protocol/` next to the original Carter captures.

## Remaining DONE gates

1. Run the existing Tk EmuBench application and the headless CLI in paired measurements on reserved Pink with matched source pins, real Carter routes and the existing minimum-duration and repeatability rules. The GUI delegates timing to the unchanged native worker. The paired scores must be within 1% using the current score formula and calibration.
2. Coordinator independently reruns the full DONE tests on the final frozen candidate before queue acceptance.

The read-only reservation check at `2026-12-01T21:39:04Z` showed the active N64 boot gate at 174/322 items. Reproduce the reservation check with `PINK_IP=192.168.2.146 support/tools/devjob.sh remote /path/to/pink-ssh.sh show` from the local CARTS support parent. The lane started zero Pink runs and measured 0/6 paired scenes, zero fresh windowed scores and zero headless Pink scores. The 1% criterion remains unevaluated. The 1,000-point reference in `reference_eb1.json` is historical. The existing desktop packaging workflow covers Mac and Windows. Availability of a Linux ARM64 Python/Tk environment and the calibrated core binaries on Pink remains unverified.

This in-progress source checkpoint skips inherited desktop packaging CI, which builds the legacy worker and fetches the wider adapter catalog. No hosted CI or required-check success is claimed for this candidate. The Rust protocol/mobile build evidence above is local and separately pinned.
