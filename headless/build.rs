// Copyright Mr.CTO

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    let target_os = std::env::var("CARGO_CFG_TARGET_OS");
    let target_arch = std::env::var("CARGO_CFG_TARGET_ARCH");
    match (target_os.as_deref(), target_arch.as_deref()) {
        (Ok("android"), Ok("aarch64")) => {
            println!("cargo:rustc-link-arg=-Wl,-z,max-page-size=16384");
            println!("cargo:rustc-link-arg=-Wl,-z,common-page-size=16384");
        }
        (Ok("ios"), _) => {
            println!(
                "cargo:rustc-link-arg-cdylib=-Wl,-install_name,@rpath/libemubench_headless.dylib"
            );
        }
        _ => {}
    }
}
