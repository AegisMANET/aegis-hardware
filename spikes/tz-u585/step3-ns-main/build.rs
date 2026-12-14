use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    fs::copy("memory.x", out.join("memory.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");
    println!("cargo:rustc-link-arg-bins=--nmagic");
    println!("cargo:rustc-link-arg-bins=-Tlink.x");
    println!("cargo:rustc-link-arg-bins=-Tdefmt.x");

    // `nsc`: link the secure image's import library (veneer addresses).
    if env::var_os("CARGO_FEATURE_NSC").is_some() {
        let implib = PathBuf::from("../secure/out-step3/secure_nsclib.o");
        println!("cargo:rerun-if-changed={}", implib.display());
        if !implib.exists() {
            panic!("{} missing: run `make -C ../secure STEP=3` first (or build with --no-default-features)", implib.display());
        }
        let abs = fs::canonicalize(&implib).unwrap();
        println!("cargo:rustc-link-arg-bins={}", abs.display());
    }
}
