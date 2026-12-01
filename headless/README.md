# Rust headless worker

Copyright Mr.CTO

This Unix software-only worker implements the existing EB3 measurement protocol in Rust. It is an opt-in candidate until the Pink comparison passes. It includes no emulator, firmware or game data. The existing C worker is retained unchanged as a comparison reference; no duplicate C++ implementation is developed.

## Build and test

From the repository root:

```sh
cargo build --release --locked --manifest-path headless/Cargo.toml
cargo test --locked --manifest-path headless/Cargo.toml -- --test-threads=1
cargo clippy --locked --manifest-path headless/Cargo.toml --all-targets -- -D warnings
```

The protocol integration test builds an original synthetic libretro core with Rust. It verifies exact EB3 fields, pitch-padding exclusion, scene capture, deterministic saved-state repetition, invalid/frozen/missing/duplicate/silent video rejection and interoperability with the existing `fcntl` measurement lock. To also compare headers and framebuffer bytes against the unchanged worker:

```sh
cc -O3 emubench/native/worker.c -o /tmp/emubench-worker-reference
EMUBENCH_REFERENCE_WORKER=/tmp/emubench-worker-reference \
  cargo test --locked --manifest-path headless/Cargo.toml -- --test-threads=1
```

The synthetic test is a protocol check. Original Carter gameplay checks are recorded separately in `STATUS.md`. Neither test establishes Pink score agreement.

## Use through the current CLI or desktop app

The existing engine already chooses a packaged native worker at this path. Install the Rust candidate there only in this isolated checkout:

```sh
mkdir -p emubench/native/bin
cp headless/target/release/emubench-worker emubench/native/bin/emubench-worker
```

With an external `CARGO_TARGET_DIR`, copy from that directory instead. Run the existing CLI or desktop application from this checkout with its normal workload, pinned core, measurement lock, minimum duration and repeatability policy. Worker hashes continue to distinguish measurement builds. Existing score formulas, profile IDs, publication rules and reference score data are unchanged. This task does not upload scores.

Direct invocation uses the existing environment and stdin contract:

```sh
EMUBENCH_CORE_PATH=/private/path/mgba_libretro.so \
EMUBENCH_WORKER_LOCK=/private/path/measure.lock \
EMUBENCH_MIN_WINDOW_MS=10000 \
headless/target/release/emubench-worker ROM_BYTES WARMUP FRAMES mGBA < game.gba
```

Use a fresh private working directory. `replay` and `diagnostic` modes read the exact `controller.bin` recording; `paced` models delivery without a physical audio/display device. `EMUBENCH_SYSTEM_DIR`, `EMUBENCH_CONTENT_NAME`, `EMUBENCH_STAGED`, `EMUBENCH_FORCE_COLOR`, `EMUBENCH_SAMPLE_PHASE` and `EMUBENCH_NO_STATE` retain their current meanings. Invalid phases are rejected. The worker takes the same process-released lock and returns75 when occupied.

The timed interval excludes checkpoint copying and hashing, and includes core execution and callback delivery. There is no renderer presentation, audio device, frame skipping, run-ahead or networking. The final scene frame is captured after timing. Single-threaded synchronous libretro callbacks are required; another callback thread invalidates a measurement. Hardware renderers and the forbidden arcade adapters are outside this candidate's scope. This is not a replacement for every existing desktop adapter.

## ARM Linux, Android and iOS builds

```sh
rustup target add aarch64-unknown-linux-gnu aarch64-linux-android aarch64-apple-ios aarch64-apple-ios-sim
cargo zigbuild --release --locked --manifest-path headless/Cargo.toml --target aarch64-unknown-linux-gnu.2.28
CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=/path/to/ndk/toolchains/llvm/prebuilt/darwin-x86_64/bin/aarch64-linux-android23-clang \
  cargo build --release --locked --manifest-path headless/Cargo.toml --target aarch64-linux-android
cargo build --release --locked --manifest-path headless/Cargo.toml --lib --target aarch64-apple-ios
cargo build --release --locked --manifest-path headless/Cargo.toml --lib --target aarch64-apple-ios-sim
```

The ARM Linux build uses the established cargo-zigbuild route with glibc2.28. A direct Zig0.17 linker invocation rejected a Rust target flag; it is not the build recipe. Android produces an ARM64 executable plus a shared and static library. iOS produces libraries for a foreground host; it is not an installed mobile application. Both expose `int emubench_headless_run(int argc, const char *const *argv)` with four or five arguments, excluding the program name. The host supplies valid strings, stdin content, bundled compatible cores, private working storage and environment, and invokes the entry serially. The library rejects simultaneous in-process runs. iOS signing, device installation, execution and background scheduling are separate from a successful library build.

The Android build sets the NDK r27 16 KiB linker options for its executable and shared library. An Android host linking the static library supplies those options to the final link. Hosts also need 16 KiB-compatible core libraries. Verify each Android ELF with the NDK's `llvm-readelf -lW` by checking every `LOAD` alignment and the `GNU_RELRO` range. [Android page-size guidance](https://developer.android.com/guide/practices/page-sizes)

The iOS dynamic library uses the install name `@rpath/libemubench_headless.dylib`. Its host must configure a runtime search path for the bundled copy.

Rust's standard library and the pinned `libc` crate are the only dependencies. Retain their distribution notices when shipping binaries. The repository MIT license and upstream libretro ABI attribution remain intact.
