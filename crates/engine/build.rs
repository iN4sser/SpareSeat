//! whisper.cpp asks a Mac for its version with a function that Rust does not link by itself.
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("macos") {
        return;
    }
    let out = std::process::Command::new("clang").arg("--print-resource-dir").output().expect("clang from the Xcode tools");
    println!("cargo:rustc-link-search=native={}/lib/darwin", String::from_utf8_lossy(&out.stdout).trim());
    println!("cargo:rustc-link-lib=static:-bundle=clang_rt.osx");
}
