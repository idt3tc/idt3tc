//! Compiles the vendored Compressonator CMP_Core (BC1-BC7 block encoders)
//! into a static library linked into idt3tc.
//!
//! The files in extern/compressonator come from the idt3tc branch of the
//! Compressonator fork, which carries the fixes for upstream's undefined
//! behaviour as commits (see extern/compressonator/README.md). They are
//! compiled as they are, together with the replacements in cmp/.

use std::env;
use std::path::PathBuf;

/// Upstream sources compiled into the library (relative to the tree root).
/// Upstream's CPUID based SIMD dispatch is replaced by cmp/ so that every
/// platform runs the same scalar code; the SIMD variants of the BC1
/// endpoint search are therefore never compiled, only stubbed for the linker.
const CMP_SOURCES: &[&str] = &[
    "cmp_core/shaders/bc1_encode_kernel.cpp",
    "cmp_core/shaders/bc2_encode_kernel.cpp",
    "cmp_core/shaders/bc3_encode_kernel.cpp",
    "cmp_core/shaders/bc4_encode_kernel.cpp",
    "cmp_core/shaders/bc5_encode_kernel.cpp",
    "cmp_core/shaders/bc6_encode_kernel.cpp",
    "cmp_core/shaders/bc7_encode_kernel.cpp",
    "cmp_core/source/cmp_core.cpp",
    "applications/_libs/cmp_math/cmp_math_common.cpp",
];

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let tree = manifest.join("extern/compressonator");

    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rerun-if-changed=extern/compressonator");
    println!("cargo::rerun-if-changed=cmp");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++14")
        .warnings(false)
        .pic(true)
        .define("NDEBUG", None)
        // Always optimized, independent of the cargo profile: the encoder
        // output of an -O0 build differs in rare blocks from the optimized
        // one, and tests must see the same bytes as release builds.
        .opt_level(3)
        .include(tree.join("cmp_core/source"))
        .include(tree.join("cmp_core/shaders"))
        .include(tree.join("applications/_libs/cmp_math"));
    for src in CMP_SOURCES {
        build.file(tree.join(src));
    }
    build.file(manifest.join("cmp/cmp_cpu_extensions.cpp"));
    build.file(manifest.join("cmp/cmp_simd_stubs.cpp"));
    build.file(manifest.join("cmp/cmp_capi.cpp"));

    let msvc_like = target_env == "msvc";
    // Same defines as upstream's CMP_Core target.
    if target_os != "windows" {
        build.define("_LINUX", None).define("ASPM_GPU", None);
    }

    // Flags are passed in the clang driver spelling; clang-cl (used by
    // cargo-xwin for the MSVC targets) needs them wrapped in /clang:.
    let clang_flag = |b: &mut cc::Build, flag: &str| {
        if msvc_like {
            b.flag(format!("/clang:{flag}"));
        } else {
            b.flag(flag);
        }
    };
    // No implicit FMA contraction: identical float results on every CPU.
    clang_flag(&mut build, "-ffp-contract=off");
    // Build paths must not leak into the objects (reproducible builds from
    // any checkout location).
    for (from, to) in [(&out, "/out"), (&manifest, "/src")] {
        clang_flag(&mut build, &format!("-ffile-prefix-map={}={to}", from.display()));
    }

    // On Windows x86, cmp_floor() uses the SSE4.1 _mm_floor_ss intrinsic,
    // which MSVC accepts without any flag but clang only for an SSE4.1
    // target. Rather than raising the CPU baseline of the whole library, an
    // SSE2 equivalent is put in place before the code is seen.
    if target_os == "windows" && (target_arch == "x86_64" || target_arch == "x86") {
        let compat = manifest.join("cmp/cmp_win_x86_compat.h");
        if msvc_like {
            build.flag(format!("/FI{}", compat.display()));
        } else {
            build.flag("-include").flag(compat.to_str().unwrap());
        }
    }

    build.compile("idt3tc_cmp_core");
}
