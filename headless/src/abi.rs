// Copyright Mr.CTO
//! Software-only libretro ABI. No emulator implementation is included.
use std::ffi::{c_char, c_void};
pub type Environment = unsafe extern "C" fn(u32, *mut c_void) -> bool;
pub type Video = unsafe extern "C" fn(*const c_void, u32, u32, usize);
pub type Audio = unsafe extern "C" fn(i16, i16);
pub type AudioBatch = unsafe extern "C" fn(*const i16, usize) -> usize;
pub type Poll = unsafe extern "C" fn();
pub type Input = unsafe extern "C" fn(u32, u32, u32, u32) -> i16;
#[repr(C)]
#[derive(Default)]
pub struct SystemInfo {
    pub name: *const c_char,
    pub version: *const c_char,
    pub extensions: *const c_char,
    pub fullpath: bool,
    pub block_extract: bool,
}
#[repr(C)]
#[derive(Default)]
pub struct Geometry {
    pub width: u32,
    pub height: u32,
    pub max_width: u32,
    pub max_height: u32,
    pub aspect: f32,
}
#[repr(C)]
#[derive(Default)]
pub struct Timing {
    pub fps: f64,
    pub sample_rate: f64,
}
#[repr(C)]
#[derive(Default)]
pub struct AvInfo {
    pub geometry: Geometry,
    pub timing: Timing,
}
#[repr(C)]
pub struct GameInfo {
    pub path: *const c_char,
    pub data: *const c_void,
    pub size: usize,
    pub meta: *const c_char,
}
#[repr(C)]
pub struct Variable {
    pub key: *const c_char,
    pub value: *const c_char,
}

pub struct Library(*mut c_void);
impl Library {
    pub unsafe fn open(path: &std::ffi::CStr) -> Result<Self, String> {
        let handle = libc::dlopen(path.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
        if handle.is_null() {
            return Err(
                "Cannot load selected core; check OS, architecture and dependencies".into(),
            );
        }
        Ok(Self(handle))
    }
    unsafe fn symbol(&self, name: &[u8]) -> *mut c_void {
        libc::dlsym(self.0, name.as_ptr().cast())
    }
}
impl Drop for Library {
    fn drop(&mut self) {
        unsafe {
            libc::dlclose(self.0);
        }
    }
}

pub struct Core {
    pub api_version: unsafe extern "C" fn() -> u32,
    pub get_region: unsafe extern "C" fn() -> u32,
    pub init: unsafe extern "C" fn(),
    pub deinit: unsafe extern "C" fn(),
    pub run: unsafe extern "C" fn(),
    pub unload_game: unsafe extern "C" fn(),
    pub get_system_info: unsafe extern "C" fn(*mut SystemInfo),
    pub get_system_av_info: unsafe extern "C" fn(*mut AvInfo),
    pub set_environment: unsafe extern "C" fn(Environment),
    pub set_video_refresh: unsafe extern "C" fn(Video),
    pub set_audio_sample: unsafe extern "C" fn(Audio),
    pub set_audio_sample_batch: unsafe extern "C" fn(AudioBatch),
    pub set_input_poll: unsafe extern "C" fn(Poll),
    pub set_input_state: unsafe extern "C" fn(Input),
    pub load_game: unsafe extern "C" fn(*const GameInfo) -> bool,
    pub serialize_size: Option<unsafe extern "C" fn() -> usize>,
    pub serialize: Option<unsafe extern "C" fn(*mut c_void, usize) -> bool>,
    pub unserialize: Option<unsafe extern "C" fn(*const c_void, usize) -> bool>,
    _library: Library,
}
impl Core {
    pub unsafe fn open(path: &std::ffi::CStr) -> Result<Self, String> {
        let library = Library::open(path)?;
        macro_rules! required {
            ($name:ident, $ty:ty) => {{
                let p = library.symbol(concat!("retro_", stringify!($name), "\0").as_bytes());
                if p.is_null() {
                    return Err(concat!("Missing libretro entry point: ", stringify!($name)).into());
                }
                std::mem::transmute::<*mut c_void, $ty>(p)
            }};
        }
        macro_rules! optional {
            ($name:ident, $ty:ty) => {{
                let p = library.symbol(concat!("retro_", stringify!($name), "\0").as_bytes());
                if p.is_null() {
                    None
                } else {
                    Some(std::mem::transmute::<*mut c_void, $ty>(p))
                }
            }};
        }
        Ok(Self {
            api_version: required!(api_version, unsafe extern "C" fn() -> u32),
            get_region: required!(get_region, unsafe extern "C" fn() -> u32),
            init: required!(init, unsafe extern "C" fn()),
            deinit: required!(deinit, unsafe extern "C" fn()),
            run: required!(run, unsafe extern "C" fn()),
            unload_game: required!(unload_game, unsafe extern "C" fn()),
            get_system_info: required!(get_system_info, unsafe extern "C" fn(*mut SystemInfo)),
            get_system_av_info: required!(get_system_av_info, unsafe extern "C" fn(*mut AvInfo)),
            set_environment: required!(set_environment, unsafe extern "C" fn(Environment)),
            set_video_refresh: required!(set_video_refresh, unsafe extern "C" fn(Video)),
            set_audio_sample: required!(set_audio_sample, unsafe extern "C" fn(Audio)),
            set_audio_sample_batch: required!(
                set_audio_sample_batch,
                unsafe extern "C" fn(AudioBatch)
            ),
            set_input_poll: required!(set_input_poll, unsafe extern "C" fn(Poll)),
            set_input_state: required!(set_input_state, unsafe extern "C" fn(Input)),
            load_game: required!(load_game, unsafe extern "C" fn(*const GameInfo) -> bool),
            serialize_size: optional!(serialize_size, unsafe extern "C" fn() -> usize),
            serialize: optional!(serialize, unsafe extern "C" fn(*mut c_void, usize) -> bool),
            unserialize: optional!(
                unserialize,
                unsafe extern "C" fn(*const c_void, usize) -> bool
            ),
            _library: library,
        })
    }
}
