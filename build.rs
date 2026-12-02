// Builds c/octets_neon.c for 32-bit ARM Linux. See the comment at the top of
// that file for why the kernels are C there and Rust everywhere else.
fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=c/octets_neon.c");
    println!("cargo::rustc-check-cfg=cfg(raptorq_arm_neon_c)");

    let arch = std::env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let std_enabled = std::env::var_os("CARGO_FEATURE_STD").is_some();
    if arch != "arm" || os != "linux" || !std_enabled {
        return;
    }

    // -mfpu=neon only lets the compiler emit NEON for this one file; whether
    // the CPU has it is checked at run time (raptorq_neon_available), as the
    // aarch64 and x86 paths do. cc keeps the target's own -mfloat-abi, so the
    // object links into soft-float (musleabi, gnueabi) and hard-float
    // (musleabihf, gnueabihf) binaries alike.
    cc::Build::new()
        .file("c/octets_neon.c")
        .flag("-mfpu=neon")
        .opt_level(3)
        .compile("raptorq_octets_neon");
    println!("cargo::rustc-cfg=raptorq_arm_neon_c");
}
