// Copyright Mr.CTO
use std::{
    fs,
    io::Write,
    os::fd::AsRawFd,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    sync::{
        atomic::{AtomicUsize, Ordering},
        OnceLock,
    },
};
static SERIAL: AtomicUsize = AtomicUsize::new(0);
struct Scratch(PathBuf);
impl Scratch {
    fn new() -> Self {
        let p = std::env::temp_dir().join(format!(
            "emubench-rust-test-{}-{}",
            std::process::id(),
            SERIAL.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&p).unwrap();
        Self(p)
    }
}
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn fixture() -> &'static Path {
    static CORE: OnceLock<PathBuf> = OnceLock::new();
    CORE.get_or_init(|| {
        let folder = std::env::var_os("CARGO_TARGET_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("target"))
            .join("test-fixtures");
        fs::create_dir_all(&folder).unwrap();
        let path = folder.join(if cfg!(target_os = "macos") {
            "fixture.dylib"
        } else {
            "fixture.so"
        });
        let output = Command::new("rustc")
            .args(["--crate-type", "cdylib", "--edition=2021", "-O"])
            .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/support/core.rs"))
            .arg("-o")
            .arg(&path)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        // Kept inside the task build directory; removed with task outputs.
        path
    })
}
fn worker(path: &Path, root: &Path, mode: u8, replay: bool, min_ms: u32, phase: &str) -> Output {
    if replay {
        fs::write(root.join("controller.bin"), vec![0; 2 * (20 + 100)]).unwrap();
    }
    let mut command = Command::new(path);
    command
        .current_dir(root)
        .args(["1", "20", "100", "Worker fixture"])
        .env("EMUBENCH_CORE_PATH", fixture())
        .env("EMUBENCH_WORKER_LOCK", root.join("measure.lock"))
        .env("EMUBENCH_MIN_WINDOW_MS", min_ms.to_string())
        .env("EMUBENCH_SAMPLE_PHASE", phase)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    if replay {
        command.arg("replay");
    }
    let mut process = command.spawn().unwrap();
    process.stdin.take().unwrap().write_all(&[mode]).unwrap();
    process.wait_with_output().unwrap()
}
fn rust() -> &'static Path {
    Path::new(env!("CARGO_BIN_EXE_emubench-worker"))
}
#[test]
fn eb3_public_contract_and_reference_headers() {
    let root = Scratch::new();
    let output = worker(rust(), &root.0, 1, true, 0, "3");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let evidence = fs::read_to_string(root.0.join("frame-evidence")).unwrap();
    let lines: Vec<_> = evidence.lines().collect();
    assert_eq!(lines.len(), 109);
    assert_eq!(&lines[..3], &["EB3", "1.0", "80000"]);
    assert_eq!(&lines[4..9], &["5", "1", "1", "3", "6"]);
    assert!(lines[9..].iter().all(|s| s.parse::<u64>().unwrap() > 0));
    let start = fs::read(root.0.join("scene-start")).unwrap();
    let end = fs::read(root.0.join("scene-end")).unwrap();
    assert_ne!(start, end);
    assert_eq!(start.len(), "32 32 1\n".len() + 32 * 32 * 4);
    if let Some(reference) = std::env::var_os("EMUBENCH_REFERENCE_WORKER") {
        let other = Scratch::new();
        let out = worker(Path::new(&reference), &other.0, 1, true, 0, "3");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
        let old = fs::read_to_string(other.0.join("frame-evidence")).unwrap();
        assert_eq!(old.lines().take(9).collect::<Vec<_>>(), lines[..9]);
        for name in ["scene-start", "scene-end"] {
            assert_eq!(
                fs::read(root.0.join(name)).unwrap(),
                fs::read(other.0.join(name)).unwrap()
            );
        }
    }
}
#[test]
fn rejects_frozen_missing_duplicate_bad_pitch_and_silent_frames() {
    for (mode, message) in [
        (0, "No motion"),
        (2, "Expected one"),
        (3, "Expected one"),
        (4, "Expected one"),
        (5, "no audio"),
    ] {
        let root = Scratch::new();
        let output = worker(rust(), &root.0, mode, false, 0, "0");
        assert!(!output.status.success(), "mode{mode}");
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(message),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
#[test]
fn replay_repeats_from_state_without_changing_scene() {
    let root = Scratch::new();
    let output = worker(rust(), &root.0, 1, true, 1000, "2");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let evidence = fs::read_to_string(root.0.join("frame-evidence")).unwrap();
    let lines: Vec<_> = evidence.lines().collect();
    let loops = lines[5].parse::<usize>().unwrap();
    assert!(loops > 1);
    assert_eq!(lines[6], "1");
    assert_eq!(lines.len(), 9 + 100 * loops);
    assert_eq!(lines[2].parse::<usize>().unwrap(), 80000 * loops);
}
#[test]
fn fcntl_lock_interoperates_and_invalid_phase_is_rejected() {
    let root = Scratch::new();
    let file = fs::File::create(root.0.join("measure.lock")).unwrap();
    let mut lock: libc::flock = unsafe { std::mem::zeroed() };
    lock.l_type = libc::F_WRLCK as _;
    lock.l_whence = libc::SEEK_SET as _;
    assert_eq!(
        unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETLK, &lock) },
        0
    );
    let out = worker(rust(), &root.0, 1, false, 0, "0");
    assert_eq!(out.status.code(), Some(75));
    drop(file);
    let out = worker(rust(), &root.0, 1, false, 0, "17");
    assert_eq!(out.status.code(), Some(1));
}
