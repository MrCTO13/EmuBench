// Copyright Mr.CTO
//! Original synthetic software core for worker acceptance/rejection tests.
use std::ffi::{c_void,c_char};
type Video=unsafe extern "C" fn(*const c_void,u32,u32,usize);
type Batch=unsafe extern "C" fn(*const i16,usize)->usize;
static mut VIDEO:Option<Video>=None;
static mut AUDIO:Option<Batch>=None;
static mut FRAME:u64=0;
static mut MODE:u8=1;
#[repr(C)] struct Info {name:*const c_char,version:*const c_char,extensions:*const c_char,fullpath:bool,block:bool}
#[repr(C)] struct Game {path:*const c_char,data:*const u8,size:usize,meta:*const c_char}
#[repr(C)] struct Geometry {width:u32,height:u32,max_width:u32,max_height:u32,aspect:f32}
#[repr(C)] struct Timing {fps:f64,sample_rate:f64}
#[repr(C)] struct Av {geometry:Geometry,timing:Timing}
#[no_mangle] unsafe extern "C" fn retro_api_version()->u32 {1}
#[no_mangle] unsafe extern "C" fn retro_get_region()->u32 {0}
#[no_mangle] unsafe extern "C" fn retro_get_system_info(p:*mut Info) {*p=Info{name:b"Worker fixture\0".as_ptr().cast(),version:b"1.0\0".as_ptr().cast(),extensions:b"bin\0".as_ptr().cast(),fullpath:false,block:false};}
#[no_mangle] unsafe extern "C" fn retro_get_system_av_info(p:*mut Av) {*p=Av{geometry:Geometry{width:32,height:32,max_width:32,max_height:32,aspect:1.0},timing:Timing{fps:60.0,sample_rate:48000.0}};}
#[no_mangle] unsafe extern "C" fn retro_set_environment(f:unsafe extern "C" fn(u32,*mut c_void)->bool) {let mut fmt=1u32;assert!(f(10,(&mut fmt as *mut u32).cast()));}
#[no_mangle] unsafe extern "C" fn retro_set_video_refresh(f:Video) {VIDEO=Some(f);}
#[no_mangle] unsafe extern "C" fn retro_set_audio_sample(_:unsafe extern "C" fn(i16,i16)) {}
#[no_mangle] unsafe extern "C" fn retro_set_audio_sample_batch(f:Batch) {AUDIO=Some(f);}
#[no_mangle] unsafe extern "C" fn retro_set_input_poll(_:unsafe extern "C" fn()) {}
#[no_mangle] unsafe extern "C" fn retro_set_input_state(_:unsafe extern "C" fn(u32,u32,u32,u32)->i16) {}
#[no_mangle] unsafe extern "C" fn retro_init() {FRAME=0;}
#[no_mangle] unsafe extern "C" fn retro_deinit() {}
#[no_mangle] unsafe extern "C" fn retro_load_game(g:*const Game)->bool {if (*g).size!=1 {return false;} MODE=*(*g).data; true}
#[no_mangle] unsafe extern "C" fn retro_unload_game() {}
#[no_mangle] unsafe extern "C" fn retro_run() {
    FRAME+=1;
    std::thread::sleep(std::time::Duration::from_micros(10));
    let mut pixels=[0u32;32*33];
    for y in 0..32 {for x in 0..32 {pixels[y*33+x]=if MODE==0 {0x123456} else {(FRAME as u32)*4096+(y*32+x) as u32};} pixels[y*33+32]=u32::MAX;}
    if MODE!=2 {VIDEO.unwrap()(pixels.as_ptr().cast(),32,32,if MODE==3 {1} else {33*4});}
    if MODE==4 {VIDEO.unwrap()(pixels.as_ptr().cast(),32,32,33*4);}
    if MODE!=5 {AUDIO.unwrap()([0i16;1600].as_ptr(),800);}
}
#[no_mangle] unsafe extern "C" fn retro_serialize_size()->usize {8}
#[no_mangle] unsafe extern "C" fn retro_serialize(data:*mut c_void,size:usize)->bool {if size!=8 {return false;} std::ptr::copy_nonoverlapping(FRAME.to_le_bytes().as_ptr(),data.cast(),8); true}
#[no_mangle] unsafe extern "C" fn retro_unserialize(data:*const c_void,size:usize)->bool {if size!=8 {return false;} let mut b=[0;8];std::ptr::copy_nonoverlapping(data.cast(),b.as_mut_ptr(),8);FRAME=u64::from_le_bytes(b);true}
