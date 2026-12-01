# Rust headless EmuBench status

Copyright Mr.CTO

State: IN PROGRESS. Based on EmuBench main `1b72b039769530d8a09602e910bb2a6a1fc61b2d`. No DONE claim and no merge.

## Source

New implementation and test core are Rust. Existing C reference, Python score engine, profiles, score references and GUI are unchanged. Rust exposes the existing EB3 protocol and optional mobile C ABI. No emulator implementation, ROM, BIOS, forbidden arcade source or OpenH264 dependency is included. The original `/Users/max/Dev/EmuBench` checkout is unchanged.

## Host evidence

- Rust macOS ARM64 release executable and libraries build.
- Protocol checks: 1/1 parameter test and 4/4 integration tests pass, including reference-worker EB3/checkpoint parity, deterministic restored repeats, invalid framebuffer/audio rejection and a real cross-process `fcntl` lock.
- Clippy all targets: zero warnings with `-D warnings`.
- Unchanged score calculation/field tests:14/14 pass. Existing engine selected the temporarily packaged Rust executable and accepted EB3 plus the real Carter hard-scene checkpoint check; the temporary binary was removed afterward.
- Actual original Cartervania gameplay: easy, normal and hard all pass their pinned starting/ending images. Rust and the unchanged native reference produce identical first9 EB3 fields on each180-frame route, including sampled picture signature, audio sample count, phase and sample count. This is3/3 routes and6 exact reference images, not a full-game compatibility claim.
- Actual gameplay screenshots: private `/Volumes/VMs/Dev/carts-codex-coordinator-evidence/emubench-headless-01/carter-{easy,normal,hard}.png`. `carter-hard.png` was visually inspected. These are native core framebuffers from original Cartervania, not generated pictures.
- Private receipt: `COORDINATOR-VERIFICATION.json` beside the screenshots. Core is pinned mGBA0.10.5, source `26b7884bc25a5933960f3cdcd98bac1ae14d42e2`, locally built core SHA256 `e09c3416461dbc2fcb488eb1554ac8a33f49f67a0cdcc5c682f692ac303a58c0`.

Exact host protocol reproduction from this checkout:

```sh
CARGO_TARGET_DIR=/Volumes/VMs/Dev/emubench-codex-build CARGO_BUILD_JOBS=1 \
EMUBENCH_REFERENCE_WORKER=/Volumes/VMs/Dev/emubench-codex-build/emubench-worker-reference \
  nice -n 19 cargo test --offline --locked --manifest-path headless/Cargo.toml -- --test-threads=1
nice -n 19 python3 /private/tmp/carts-emubench-protocol-qa.py
```

The private helper orchestrates existing pinned Carter routes and records binary/core/input pins; it never uploads scores or media. Its timing fields are unaccepted host diagnostics on a busy Mac, not a within1% result.

## Build, installation and hardware

| Target | Build | Installation / execution |
| --- | --- | --- |
| macOS ARM64 | release executable and libraries PASS | Protocol fixture and real Carter gameplay executed privately, no game window/audio |
| Android ARM64 API23 | release executable, shared/static library PASS | Not installed or executed on hardware |
| iOS ARM64 device | release static/dynamic library PASS | Not installed or executed on an iPhone |
| iOS ARM64 simulator | release static/dynamic library PASS | Runtime validation pending |
| Pink H700 | ARM64 Linux glibc2.28 release executable and libraries PASS; paired run pending | External device claim respected; no Codex device job started |

Exact mobile build commands are in README.md. Artifact architecture and the exported `emubench_headless_run` symbol were inspected. Build success establishes neither mobile runtime compatibility nor score agreement.

## Remaining DONE gates

1. Freeze a permitted core, real workload routes, renderer/settings, binary hashes and the existing windowed baseline. Run paired headless/windowed measurements on Pink using the shared device slot and the existing minimum-duration/repeatability rules. Every accepted score must be within1%; do not change calibration, formulas, workload or tolerance to obtain a pass.
2. Finish Android and iOS runtime/link validation where available; keep it separate from the completed ARM64 builds.
3. Coordinator independently reruns full DONE tests on the final frozen candidate, commits evidence, then marks queue DONE. The current result is source/build/protocol progress only.

Pink blocker was known at15:39 America/Toronto when this task started: live external claude2 claim. NEVER Graphite, never override another holder, never interrupt an active game. Source/build work continues while waiting. Own build outputs will be removed when no longer used; private review evidence and original source/media are preserved.

This in-progress source checkpoint skips inherited desktop packaging CI, which builds the legacy worker and fetches the wider adapter catalog. No hosted CI or required-check success is claimed for this candidate. The Rust protocol/mobile build evidence above is local and separately pinned.
