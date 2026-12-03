// Copyright Mr.CTO
//! Rust software-only EB3 worker. Existing score formulas and protocol IDs are unchanged.
//! A run owns one process/measurement lock. Core callbacks must be synchronous on
//! the calling thread; callbacks on another thread invalidate the run.
mod abi;
use abi::*;
use std::{
    cell::Cell,
    ffi::{c_char, c_void, CStr, CString},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::{fd::AsRawFd, unix::ffi::OsStrExt},
    path::PathBuf,
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};

const PERIOD: u32 = 17;
const FNV: u64 = 1099511628211;
const SEED: u64 = 2166136261;
static ACTIVE: AtomicBool = AtomicBool::new(false);
static WRONG_THREAD: AtomicBool = AtomicBool::new(false);
thread_local! { static CURRENT: Cell<*mut State> = const { Cell::new(std::ptr::null_mut()) }; }

struct State {
    origin: Instant,
    renders: u32,
    bytes: usize,
    format: u32,
    audio: u64,
    snes: bool,
    can_dupe: bool,
    force_color: bool,
    buttons: u16,
    verify: bool,
    index: u32,
    phase: u32,
    pending: Vec<u8>,
    width: u32,
    height: u32,
    ready: bool,
    excluded: u64,
    previous: Option<u64>,
    changes: u32,
    unchanged: u32,
    longest: u32,
    samples: u32,
    signature: u64,
    capture: Option<&'static str>,
    error: Option<String>,
    shutdown: bool,
    system_dir: CString,
}
impl State {
    fn new(snes: bool, can_dupe: bool, phase: u32) -> Result<Self, String> {
        let system = std::env::var_os("EMUBENCH_SYSTEM_DIR").unwrap_or_else(|| ".".into());
        Ok(Self {
            origin: Instant::now(),
            renders: 0,
            bytes: 2,
            format: 0,
            audio: 0,
            snes,
            can_dupe,
            force_color: std::env::var_os("EMUBENCH_FORCE_COLOR").is_some(),
            buttons: 0,
            verify: false,
            index: 0,
            phase,
            pending: Vec::new(),
            width: 0,
            height: 0,
            ready: false,
            excluded: 0,
            previous: None,
            changes: 0,
            unchanged: 0,
            longest: 0,
            samples: 0,
            signature: SEED,
            capture: None,
            error: None,
            shutdown: false,
            system_dir: CString::new(system.as_bytes()).map_err(|_| "Invalid system directory")?,
        })
    }
    fn now(&self) -> u64 {
        self.origin.elapsed().as_nanos() as u64
    }
    fn hash(&mut self) {
        if !self.ready {
            return;
        }
        self.ready = false;
        let mut sample = (14695981039346656037u64 ^ self.width as u64).wrapping_mul(FNV);
        sample = (sample ^ self.height as u64).wrapping_mul(FNV);
        for &byte in &self.pending {
            sample = (sample ^ byte as u64).wrapping_mul(FNV);
        }
        if let Some(previous) = self.previous {
            if sample != previous {
                self.changes += 1;
                self.unchanged = 0;
            } else {
                self.unchanged += 1;
                self.longest = self.longest.max(self.unchanged);
            }
        }
        self.previous = Some(sample);
        self.samples += 1;
        self.signature = (self.signature ^ sample).wrapping_mul(FNV);
    }
}
fn state<T>(f: impl FnOnce(&mut State) -> T) -> Option<T> {
    CURRENT.with(|slot| {
        let p = slot.get();
        if p.is_null() {
            WRONG_THREAD.store(true, Ordering::Relaxed);
            None
        } else {
            Some(f(unsafe { &mut *p }))
        }
    })
}
fn access<T>(f: impl FnOnce(&mut State) -> T) -> T {
    state(f).expect("worker state installed")
}
struct EntryGuard;
impl Drop for EntryGuard {
    fn drop(&mut self) {
        CURRENT.with(|p| p.set(std::ptr::null_mut()));
        ACTIVE.store(false, Ordering::Release);
    }
}
unsafe extern "C" fn environment(command: u32, data: *mut c_void) -> bool {
    state(|s| {
        if data.is_null() && command != 7 && command != 51 {
            return false;
        }
        match command {
            7 => {
                s.shutdown = true;
                true
            }
            9 => {
                *data.cast::<*const c_char>() = s.system_dir.as_ptr();
                true
            }
            31 => {
                *data.cast::<*const c_char>() = c".".as_ptr();
                true
            }
            3 => {
                *data.cast::<bool>() = s.can_dupe;
                true
            }
            10 => {
                let format = *data.cast::<u32>();
                if format > 2 {
                    return false;
                }
                s.format = format;
                s.bytes = if format == 1 { 4 } else { 2 };
                true
            }
            15 => {
                let variable = &mut *data.cast::<Variable>();
                if variable.key.is_null() {
                    return false;
                }
                let value: Option<&[u8]> = match CStr::from_ptr(variable.key).to_bytes() {
                    b"mgba_frameskip" => Some(b"0\0"),
                    b"mgba_use_bios" => Some(b"OFF\0"),
                    b"mgba_skip_bios" => Some(b"ON\0"),
                    b"mgba_idle_optimization" => Some(b"Don't Remove\0"),
                    b"sameboy_model" if s.force_color => Some(b"Game Boy Color\0"),
                    b"gambatte_gb_hwmode" if s.force_color => Some(b"GBC\0"),
                    b"bsnes_run_ahead_frames" => Some(b"OFF\0"),
                    _ => None,
                };
                variable.value = value.map_or(std::ptr::null(), |v| v.as_ptr().cast());
                value.is_some()
            }
            17 => {
                *data.cast::<bool>() = false;
                true
            }
            47 => {
                *data.cast::<i32>() = 3;
                true
            }
            51 => true,
            _ => false,
        }
    })
    .unwrap_or(false)
}
unsafe extern "C" fn video(buffer: *const c_void, width: u32, height: u32, pitch: usize) {
    state(|s| {
        let geometry = if s.snes {
            (width == 256 || width == 512) && (200..=512).contains(&height)
        } else {
            (16..=4096).contains(&width) && (16..=4096).contains(&height)
        };
        let row = width as usize * s.bytes;
        if buffer.is_null()
            || buffer as usize == usize::MAX
            || !geometry
            || pitch < row
            || pitch.checked_mul(height as usize).is_none()
        {
            s.error = Some("Expected one completed software framebuffer per timed frame".into());
            return;
        }
        if let Some(name) = s.capture {
            let result = (|| -> std::io::Result<()> {
                let mut out = File::create(name)?;
                writeln!(out, "{width} {height} {}", s.format)?;
                for y in 0..height as usize {
                    out.write_all(std::slice::from_raw_parts(
                        buffer.cast::<u8>().add(y * pitch),
                        row,
                    ))?;
                }
                out.flush()
            })();
            if let Err(error) = result {
                s.error = Some(format!("Could not save diagnostic frame: {error}"));
            }
        }
        if s.verify && (s.index + s.phase) % PERIOD == 0 {
            let start = s.now();
            s.pending.resize(row * height as usize, 0);
            for y in 0..height as usize {
                std::ptr::copy_nonoverlapping(
                    buffer.cast::<u8>().add(y * pitch),
                    s.pending.as_mut_ptr().add(y * row),
                    row,
                );
            }
            s.width = width;
            s.height = height;
            s.ready = true;
            s.excluded += s.now() - start;
        }
        s.renders += 1;
    });
}
unsafe extern "C" fn audio(_: i16, _: i16) {
    state(|s| s.audio += 1);
}
unsafe extern "C" fn audio_batch(buffer: *const i16, frames: usize) -> usize {
    if !buffer.is_null() {
        state(|s| s.audio += frames as u64);
    }
    frames
}
unsafe extern "C" fn poll() {}
unsafe extern "C" fn input(port: u32, device: u32, index: u32, id: u32) -> i16 {
    if port != 0 || device != 1 || index != 0 {
        return 0;
    }
    state(|s| {
        if id == 256 {
            s.buttons as i16
        } else {
            i16::from(id < 16 && s.buttons & (1 << id) != 0)
        }
    })
    .unwrap_or(0)
}

fn number(value: &str, min: usize, max: usize) -> Result<usize, String> {
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err("Invalid measurement parameters".into());
    }
    let n: usize = value
        .parse()
        .map_err(|_| "Invalid measurement parameters")?;
    if !(min..=max).contains(&n) {
        return Err("Invalid measurement parameters".into());
    }
    Ok(n)
}
fn env_number(key: &str, max: usize) -> Result<Option<usize>, String> {
    std::env::var(key)
        .ok()
        .map(|s| number(&s, 0, max))
        .transpose()
}
fn claim_slot() -> Result<File, (i32, String)> {
    let path = std::env::var_os("EMUBENCH_WORKER_LOCK")
        .ok_or((1, "Missing measurement lock path".into()))?;
    use std::os::unix::fs::OpenOptionsExt;
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(path)
        .map_err(|e| (1, format!("Cannot open measurement lock: {e}")))?;
    let mut lock: libc::flock = unsafe { std::mem::zeroed() };
    lock.l_type = libc::F_WRLCK as _;
    lock.l_whence = libc::SEEK_SET as _;
    if unsafe { libc::fcntl(file.as_raw_fd(), libc::F_SETLK, &lock) } != 0 {
        let error = std::io::Error::last_os_error();
        let busy = matches!(
            error.raw_os_error(),
            Some(libc::EAGAIN) | Some(libc::EACCES)
        );
        return Err((
            if busy { 75 } else { 1 },
            format!("Cannot lock measurement slot: {error}"),
        ));
    }
    Ok(file)
}
fn check_callback() -> Result<(), String> {
    if WRONG_THREAD.load(Ordering::Relaxed) {
        return Err("Core callbacks on another thread are unsupported".into());
    }
    access(|s| match &s.error {
        Some(error) => Err(error.clone()),
        None => Ok(()),
    })
}
fn now() -> u64 {
    access(|s| s.now())
}
fn wait_until(target: u64) {
    loop {
        let current = now();
        if current >= target {
            break;
        }
        std::thread::sleep(Duration::from_nanos(target - current));
    }
}
struct Session<'a>(&'a Core, bool);
impl Drop for Session<'_> {
    fn drop(&mut self) {
        unsafe {
            if self.1 {
                (self.0.unload_game)();
            }
            (self.0.deinit)();
        }
    }
}

/// Entry for Unix desktop/Android workers and a foreground iOS host. Paths and
/// environment must refer to app-private storage; the host must invoke serially.
/// No display, audio device, network, upload, frame skip, or run-ahead is used.
pub fn run(args: &[String]) -> Result<(), (i32, String)> {
    if ACTIVE
        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
        .is_err()
    {
        return Err((75, "Another worker is active in this process".into()));
    }
    let _entry = EntryGuard;
    WRONG_THREAD.store(false, Ordering::Relaxed);
    let _lock = claim_slot()?;
    run_locked(args).map_err(|e| (1, e))
}
fn run_locked(args: &[String]) -> Result<(), String> {
    if args.len() != 4 && args.len() != 5 {
        return Err(
            "Expected ROM byte count, warm-up frames, measured frames and core name".into(),
        );
    }
    let bytes = number(&args[0], 0, 32 * 1024 * 1024)?;
    let warmup = number(&args[1], 0, 1_000_000)?;
    let frames = number(&args[2], 100, 1_000_000)?;
    let name = &args[3];
    // The new worker intentionally has no forbidden arcade adapter.
    if name == "FinalBurn Neo" || name == "MAME" {
        return Err("Core is outside this worker's permitted adapter scope".into());
    }
    let mode = args.get(4).map(String::as_str);
    if !matches!(mode, None | Some("replay" | "diagnostic" | "paced")) {
        return Err("Unknown workload mode".into());
    }
    let diagnostic = mode == Some("diagnostic");
    let paced = mode == Some("paced");
    let replay = if matches!(mode, Some("replay" | "diagnostic")) {
        let recording =
            fs::read("controller.bin").map_err(|e| format!("Invalid controller recording: {e}"))?;
        if recording.len() != 2 * (warmup + frames) {
            return Err("Invalid controller recording".into());
        }
        Some(recording)
    } else {
        None
    };
    let min_window = if paced || diagnostic {
        0
    } else {
        env_number("EMUBENCH_MIN_WINDOW_MS", 600_000)?.unwrap_or(0) as u64 * 1_000_000
    };
    let phase = env_number("EMUBENCH_SAMPLE_PHASE", 16)?
        .map(|p| p as u32)
        .unwrap_or_else(|| {
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64;
            ((t ^ (std::process::id() as u64).wrapping_mul(0x9E3779B97F4A7C15)) % 17) as u32
        });
    let snes = matches!(name.as_str(), "Snes9x" | "bsnes" | "CartsSNES");
    let mut state_box = Box::new(State::new(snes, name == "Gambatte", phase)?);
    CURRENT.with(|p| p.set(&mut *state_box));
    // The pointer is cleared before State is freed, including on an early error.
    struct Clear;
    impl Drop for Clear {
        fn drop(&mut self) {
            CURRENT.with(|p| p.set(std::ptr::null_mut()));
        }
    }
    let _clear = Clear;
    #[cfg(target_os = "macos")]
    unsafe {
        libc::pthread_set_qos_class_self_np(libc::qos_class_t::QOS_CLASS_USER_INTERACTIVE, 0);
    }
    let core_path = std::env::var_os("EMUBENCH_CORE_PATH").ok_or("Missing core path")?;
    let path = CString::new(core_path.as_bytes()).map_err(|_| "Invalid core path")?;
    let core = unsafe { Core::open(&path)? };
    if unsafe { (core.api_version)() } != 1 {
        return Err("Unsupported libretro API".into());
    }
    let mut info = SystemInfo::default();
    unsafe {
        (core.get_system_info)(&mut info);
    }
    if info.name.is_null() || unsafe { CStr::from_ptr(info.name).to_bytes() } != name.as_bytes() {
        return Err("Selected library does not identify as the requested emulator".into());
    }
    if info.version.is_null() {
        return Err("Invalid core version".into());
    }
    let version = unsafe { CStr::from_ptr(info.version) }
        .to_str()
        .map_err(|_| "Invalid core version")?
        .to_owned();
    if version.is_empty()
        || version.len() > 80
        || !version
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"().-+_ ".contains(&c))
    {
        return Err("Invalid core version".into());
    }
    let mut rom = vec![0; bytes];
    std::io::stdin()
        .read_exact(&mut rom)
        .map_err(|_| "Unable to read ROM into memory")?;
    unsafe {
        (core.set_environment)(environment);
        (core.set_video_refresh)(video);
        (core.set_audio_sample)(audio);
        (core.set_audio_sample_batch)(audio_batch);
        (core.set_input_poll)(poll);
        (core.set_input_state)(input);
        (core.init)();
    }
    let mut session = Session(&core, false);
    let filename = std::env::var_os("EMUBENCH_CONTENT_NAME")
        .unwrap_or_else(|| if snes { "workload.sfc" } else { "workload.gba" }.into());
    let filename = CString::new(filename.as_bytes()).map_err(|_| "Invalid content name")?;
    let mut game = GameInfo {
        path: filename.as_ptr(),
        data: rom.as_ptr().cast(),
        size: bytes,
        meta: std::ptr::null(),
    };
    if bytes == 0 && std::env::var_os("EMUBENCH_STAGED").is_some() {
        if !info.fullpath {
            return Err("Core requires in-memory content".into());
        }
        game.data = std::ptr::null();
    } else if info.fullpath {
        let staged = PathBuf::from(std::ffi::OsStr::from_bytes(filename.as_bytes()));
        fs::write(staged, &rom)
            .map_err(|e| format!("Could not stage input for a full-path core: {e}"))?;
        game.data = std::ptr::null();
        game.size = 0;
    }
    if !unsafe { (core.load_game)(&game) } {
        return Err("Core could not load this ROM".into());
    }
    session.1 = true;
    let set_buttons = |i: usize| {
        if let Some(recording) = &replay {
            access(|s| s.buttons = u16::from_le_bytes([recording[i * 2], recording[i * 2 + 1]]));
        }
    };
    for i in 0..warmup {
        set_buttons(i);
        if replay.is_some() && !diagnostic && i + 1 == warmup {
            access(|s| s.capture = Some("scene-start"));
        }
        unsafe {
            (core.run)();
        }
        check_callback()?;
    }
    access(|s| {
        s.capture = None;
        s.audio = 0;
        s.error = None;
    });
    let mut av = AvInfo::default();
    unsafe {
        (core.get_system_av_info)(&mut av);
    }
    let region = unsafe { (core.get_region)() };
    if !matches!(region, 0 | 1) || !av.timing.fps.is_finite() || av.timing.fps <= 0.0 {
        return Err("Invalid console video timing".into());
    }
    fs::write("video-rate", format!("{} {:.17}\n", region, av.timing.fps))
        .map_err(|e| e.to_string())?;
    if paced
        && (!(45.0..=75.0).contains(&av.timing.fps)
            || !(8000.0..=192000.0).contains(&av.timing.sample_rate))
    {
        return Err("Unsupported core refresh rate or audio sample rate".into());
    }
    let mut saved = None;
    if min_window > 0 && replay.is_some() && std::env::var_os("EMUBENCH_NO_STATE").is_none() {
        if let (Some(size), Some(save), Some(load)) =
            (core.serialize_size, core.serialize, core.unserialize)
        {
            let size = unsafe { size() };
            if size > 0 && size <= 512 * 1024 * 1024 {
                let mut data = vec![0u8; size];
                if unsafe { save(data.as_mut_ptr().cast(), size) } {
                    if !unsafe { load(data.as_ptr().cast(), size) } {
                        return Err("Core could not restore the scene start".into());
                    }
                    saved = Some(data);
                }
            }
        }
    }
    let mut timings = Vec::with_capacity(frames);
    let mut late = 0;
    let mut missing = 0u64;
    let mut timed_ns = 0u64;
    let mut loops = 0;
    let mut first_signature = 0;
    let mut consistent = true;
    let epoch = now();
    let mut last = epoch;
    let reserve = if paced {
        (2.0 * av.timing.sample_rate / av.timing.fps) as u64
    } else {
        0
    };
    loop {
        access(|s| s.signature = SEED);
        for i in 0..frames {
            set_buttons(warmup + i);
            if paced {
                wait_until(epoch + (i as f64 * 1e9 / av.timing.fps) as u64);
            }
            let supplied = access(|s| {
                s.verify = !diagnostic;
                s.index = i as u32;
                s.renders = 0;
                s.excluded = 0;
                s.audio
            });
            unsafe {
                (core.run)();
            }
            let current = now();
            check_callback()?;
            let (renders, excluded) = access(|s| (s.renders, s.excluded));
            if (!diagnostic && renders != 1) || current <= last + excluded {
                return Err("Expected one completed software framebuffer per timed frame and a positive duration".into());
            }
            if paced {
                if current > epoch + ((i + 1) as f64 * 1e9 / av.timing.fps) as u64 {
                    late += 1;
                }
                let consumed = ((current - epoch) as f64 * (av.timing.sample_rate / 1e9)) as u64;
                if consumed > reserve + supplied + missing {
                    missing = consumed - reserve - supplied;
                }
            }
            if timings.len() >= 1_000_000 {
                return Err("Frame trace limit reached".into());
            }
            timings.push(current - last - excluded);
            timed_ns += current - last - excluded;
            access(State::hash);
            last = if paced { current } else { now() };
        }
        let signature = access(|s| s.signature);
        if loops == 0 {
            first_signature = signature;
        } else if saved.is_some() && signature != first_signature {
            consistent = false;
        }
        loops += 1;
        if timed_ns >= min_window || timings.len() + frames > 1_000_000 {
            break;
        }
        if let Some(data) = &saved {
            if !unsafe { (core.unserialize.unwrap())(data.as_ptr().cast(), data.len()) } {
                return Err("Core could not restore the scene start".into());
            }
        } else if replay.is_some() {
            break;
        }
        last = now();
    }
    access(|s| s.verify = false);
    check_callback()?;
    if access(|s| s.shutdown) {
        return Err("Emulator requested shutdown".into());
    }
    if !diagnostic && access(|s| s.changes == 0 || s.longest >= 30) {
        return Err(
            "No motion across framebuffer checkpoints or a sustained duplicate frame sequence"
                .into(),
        );
    }
    let (audio, changes, samples) = access(|s| (s.audio, s.changes, s.samples));
    if audio == 0 {
        return Err("Core emitted no audio samples".into());
    }
    if paced {
        fs::write(
            "paced-result",
            format!(
                "{} {late} {missing} {:.9} {:.9}\n",
                timings.len(),
                av.timing.fps,
                av.timing.sample_rate
            ),
        )
        .map_err(|e| e.to_string())?;
    }
    let mut out =
        std::io::BufWriter::new(File::create("frame-evidence").map_err(|e| e.to_string())?);
    writeln!(out,"EB3\n{version}\n{audio}\n{first_signature:016x}\n{changes}\n{loops}\n{}\n{phase}\n{samples}",u8::from(consistent)).map_err(|e|e.to_string())?;
    for value in timings {
        writeln!(out, "{value}").map_err(|e| e.to_string())?;
    }
    out.flush().map_err(|e| e.to_string())?;
    if replay.is_some() {
        access(|s| {
            s.renders = 0;
            s.capture = Some(if diagnostic {
                "final-frame"
            } else {
                "scene-end"
            });
        });
        unsafe {
            (core.run)();
        }
        check_callback()?;
        if access(|s| s.renders) != 1 {
            return Err("Incomplete visual checkpoint".into());
        }
        access(|s| s.capture = None);
    }
    drop(session);
    Ok(())
}
pub fn main_from_env() -> i32 {
    match run(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => 0,
        Err((code, message)) => {
            eprintln!("{message}");
            code
        }
    }
}
/// Mobile C ABI entry. The host supplies the same argv (without program name)
/// and private environment/storage as the CLI. Returns 75 if already running.
/// # Safety
/// `argv` must address `argc` valid NUL-terminated strings for this call.
#[no_mangle]
pub unsafe extern "C" fn emubench_headless_run(argc: i32, argv: *const *const c_char) -> i32 {
    if !(4..=5).contains(&argc) || argv.is_null() {
        return 1;
    }
    let mut args = Vec::new();
    for &p in std::slice::from_raw_parts(argv, argc as usize) {
        if p.is_null() {
            return 1;
        }
        match CStr::from_ptr(p).to_str() {
            Ok(s) => args.push(s.to_owned()),
            Err(_) => return 1,
        }
    }
    match run(&args) {
        Ok(()) => 0,
        Err((code, message)) => {
            eprintln!("{message}");
            code
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parameters_reject_overflow_and_invalid_phase() {
        for value in ["", "-1", "1x", "1000001", "99999999999999999999999"] {
            assert!(number(value, 0, 1_000_000).is_err());
        }
        assert_eq!(number("1000000", 0, 1_000_000).unwrap(), 1_000_000);
    }
}
