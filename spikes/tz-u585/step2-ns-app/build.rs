use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    // Put our TF-M NS memory.x where the linker finds it (instead of embassy's full-chip one).
    fs::copy("memory.x", out.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");

    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");

    #[cfg(feature = "psa-smoke")]
    psa_smoke();
}

/// Compile the two TF-M NS interface files needed for psa_framework_version()
/// and link the CMSE import library (s_veneers.o) exported by the secure build.
#[cfg(feature = "psa-smoke")]
fn psa_smoke() {
    println!("cargo:rerun-if-env-changed=TFM_API_NS");
    let api = PathBuf::from(
        env::var("TFM_API_NS").expect("psa-smoke needs TFM_API_NS=<tfm/out/build_s/api_ns>"),
    );
    let inc = api.join("interface/include");
    let src = api.join("interface/src");
    cc::Build::new()
        .compiler("arm-none-eabi-gcc")
        .include(&inc)
        .file(src.join("tfm_tz_psa_ns_api.c"))
        .file(src.join("os_wrapper/tfm_ns_interface_bare_metal.c"))
        // cc derives -march/-mfloat-abi from the Rust target. TF-M's own casts
        // to veneer_fn trip -Wcast-function-type; that is upstream code.
        .warnings(false)
        .compile("tfm_ns_api");
    let veneers = api.join("interface/lib/s_veneers.o");
    assert!(veneers.exists(), "missing {}", veneers.display());
    println!("cargo:rustc-link-arg-bins={}", veneers.display());
    println!("cargo:rerun-if-changed={}", veneers.display());
}
