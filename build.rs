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
    // aarch64 and x86 paths do.
    let mut build = cc::Build::new();
    build.file("c/octets_neon.c").flag("-mfpu=neon").opt_level(3);
    // A target with NEON in its baseline (thumbv7neon-*) already assumes the
    // CPU has it, so skip the run-time probe. This also avoids getauxval,
    // which some C libraries (older uClibc) do not have.
    let features = std::env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    if features.split(',').any(|f| f == "neon") {
        build.define("RAPTORQ_NEON_BASELINE", None);
    }
    // A soft-float target's compiler defaults to -mfloat-abi=soft, under which
    // GCC's arm_neon.h refuses to compile ("NEON intrinsics not available with
    // the soft-float ABI"). softfp uses the FPU and NEON inside functions but
    // passes arguments as soft does, so the object still links into a
    // musleabi/gnueabi binary. Hard-float targets keep their own -mfloat-abi.
    let target = std::env::var("TARGET").unwrap_or_default();
    let abi = std::env::var("CARGO_CFG_TARGET_ABI").unwrap_or_default();
    if !abi.ends_with("hf") && !target.ends_with("hf") {
        build.flag("-mfloat-abi=softfp");
    }
    build.compile("raptorq_octets_neon");
    println!("cargo::rustc-cfg=raptorq_arm_neon_c");
}
