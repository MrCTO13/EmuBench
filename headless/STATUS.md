# Rust headless EmuBench status

Copyright Mr.CTO

**PARTIAL — complete calibrated suite remains open.** Independent coordinator testing on Pink finished 2026-12-01 at 19:51 America/Toronto, source `2c1c96fe62083e5e78f48317b4330e20a6b88779`. Six ordinary console-speed comparisons pass within 1%; the unchanged EB1 scorer reports only the SNES component because the available mGBA binary is not the published calibration pin. No complete EB1 headline or full DONE is claimed.

## Independent Pink checkpoint

The real, unchanged Tk Desktop Run button and normal headless CLI ran sequentially on the same Pink, with matched ROM/core/hardware/profile/checkpoints. The window was mapped on task-owned Xvfb :93; the physical display and production installation were untouched. Source, formula, reference, weights, minimum10-second windows and3% spread gate were unchanged. Each of the12 accepted scores used3 fresh timed processes:36 timing passes in total, with5-second default cooldowns. All required SPC700/Memory accuracy gates passed; optional65C816/ARM/Thumb failures remain visible in both modes.

| Scene | Windowed × speed | Headless × speed | Difference |
| --- | ---: | ---: | ---: |
| GBA easy | 2.499245686 | 2.491590802 | 0.3063% |
| GBA normal | 2.394485589 | 2.386375496 | 0.3387% |
| GBA hard | 2.305109866 | 2.313356648 | 0.3578% |
| SNES easy | 2.972299287 | 2.987432125 | 0.5091% |
| SNES normal | 3.070156756 | 3.080186901 | 0.3267% |
| SNES hard | 3.032259133 | 3.038562729 | 0.2079% |

The unmodified `score.device_score` returns SNES1003 windowed versus1007 headless (0.3988%); both full-suite headlines are `None`, missing GBA with reason `not the pinned reference emulator`. The available official ARM64 mGBA core SHA256 is `b69b752ded6abc1f314fb8a88ccad9c1a7e721a1d65bb704418c38de03a24f52`. No new calibration,1000-point substitute or scoring override was introduced. The SNES core matches the published `86a9e0cacb8ae13ee90c40c711991692a5463cc9a2c8dc8c2a2d1b27b00d208d` pin.

Independent mobile rebuilds: Android executable/shared/static3/3, iOS-device static/dynamic2/2 and iOS-simulator static/dynamic2/2. H700 executable/shared/static3/3 plus the unchanged C reference build:11 artifacts total. Android shared ELF has4 LOAD segments aligned16KiB; iOS dylib install name is `@rpath/libemubench_headless.dylib`. Build evidence is separate from the earlier emulator/simulator runtime tests below; no physical mobile compatibility claim.

Private evidence root: `/Volumes/VMs/Dev/carts-codex-coordinator-evidence/emubench-headless-01/`.
- `PINK-COORDINATOR-VERIFICATION.json`, `COORDINATOR-REBUILD.json` and `pink-pair-20261202/pair-results/{PAIR-RESULT,DEVICE-SCORES,EVIDENCE-SHA256}.json` retain the complete structured receipts.
- Actual games: `pink-pair-20261202/pair-results/gba-real-game.png` (240×160 Cartervania) and `snes-real-game.png` (256×224 Super Carter Bros.3), both independently viewed. Six real Desktop-window PNGs accompany the twelve results. These are native game frames and actual Tk screenshots.
- The first untimed screenshot replay used an adapter key where a display name was required; only that capture was repaired. No accepted timing run was discarded or repeated.

Reproduce builds from this checkout:
```sh
sh /Volumes/VMs/Dev/carts-codex-coordinator-evidence/emubench-headless-01/pink-build.sh
```
The private driver requires a new shared devjob reservation, same pinned private workload inputs and Python/Tk dependencies, plus a task-owned X display. After staging in the new private device root, run on Pink with that claim's actual owner PID:
```sh
EMUBENCH_QA_ROOT="$PRIVATE_DEVICE_ROOT" EMUBENCH_OWNER_PID="$DEVJOB_OWNER"   EMUBENCH_HOME="$PRIVATE_DEVICE_ROOT/pair/home" DISPLAY=:93   PYTHONPATH="$PRIVATE_DEVICE_ROOT/pair/windowed:$PRIVATE_DEVICE_ROOT/site-packages"   "$PRIVATE_DEVICE_ROOT/runtime/python/bin/python3"   "$PRIVATE_DEVICE_ROOT/pink-pair-qa.py"
```
Copy `pink-pair-qa.py` from the private evidence root; do not copy generated credentials, ROMs or raw device logs into Git. ClaimPID14800 was released normally, and only this job's private runtime, display, media copies, generated credentials and logs were removed. Original media and active files of other jobs were preserved. Graphite was never accessed.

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

The private helper runs the pinned Carter routes and records binary, core and input hashes without uploading results. Host timings are diagnostic. Fresh paired Pink evidence is reported above.

For the SNES evidence, export only `snes` and `libretro` from the exact local CartsSNES source pin into a private `SNES_EXPORT` and run `nice -n 19 make -C "$SNES_EXPORT/libretro" -j 2 VERSION=888033dfbc1f host`. From the EmuBench checkout, run the private helper below with the project's existing Python dependencies. For GBA, use `--console gba` with the pinned Cartervania and locally built mGBA 0.10.5. Both receipts record ROM, core and worker hashes. The restored passes exercise the 10-second host repeat path. The complete calibrated Pink suite remains a separate score gate.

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
| Pink H700 | ARM64 Linux glibc2.28 executable/shared/static PASS | 12 accepted score runs, 6/6 console-speed pairs within1%; 2 actual game captures; private virtual display, no physical installation |

Exact mobile build commands are in README.md. Artifact architecture and the exported `emubench_headless_run` symbol were inspected. Build success establishes neither mobile runtime compatibility nor score agreement.

The earlier private `FINAL-BUILD-VERIFICATION.json` records10 artifacts, including both Linux ARM64 workers. The Rust ELF's highest required glibc symbol version is 2.28. The unchanged C worker's highest is 2.17. The private `PINK-PAIR.md` records how to re-create the two workers and compare the existing app and CLI using the pinned score inputs.

All five final mobile runs used `headless/tests/support/core.rs` and the same authored 100-frame fixture. The nine EB3 header fields matched. The start and end checkpoint files had matching SHA-256 digests across all five executions. The mobile library hosts also checked rejection of an invalid argument count.

- Both Android ELF outputs have four 16 KiB-aligned LOAD segments and 16 KiB-aligned RELRO ends. The prior binaries had 4 KiB LOAD alignment. The three runtime tests used the rebuilt outputs on an API 36 emulator with 4 KiB pages. Runtime on a 16 KiB-page Android system remains untested.
- Both iOS dylibs use `@rpath/libemubench_headless.dylib`. The simulator's shared host ran from a relocated bundle. Darwin chose the shared library in the first purported static test. The corrected host had only the archive on its link path, defined the exported symbol, carried no worker dylib dependency and passed. The installed iOS 27.0 simulator runtime supported the selected iPhone 17 Pro type.
- No physical mobile device was used. The private runtime receipt, alignment receipt and commands are under `emubench-headless-01/mobile-protocol/` next to the original Carter captures.

## Remaining DONE gate

Obtain the exact already-published ARM64 mGBA calibration binary, then independently reproduce all three GBA calibrated scenes with the unchanged score engine and reference. The ordinary six-scene within1% result is valid evidence, but does not fabricate the missing complete EB1 headline. The earlier outside Pink reservation was resolved normally; the remaining limitation is the exact GBA calibration pin.

Inherited desktop packaging CI builds the legacy worker and broader adapter catalog; it was not changed or claimed as green. All listed build/runtime proof is local and separately scoped. No branch was merged.

Completed coordinator build outputs and raw logs were removed after the receipts and private screenshots were retained. No running job used those files.
