//! Build script for `edgenote-desktop`.
//!
//! On Windows, embeds `assets/icon.ico` and PE version metadata into `edgenote.exe` via `winres`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    #[cfg(target_os = "windows")]
    embed_windows_resources();
}

#[cfg(target_os = "windows")]
fn embed_windows_resources() {
    let mut res = winres::WindowsResource::new();
    res.set_icon("assets/icon.ico")
        .set("ProductName", "EdgeNote")
        .set("FileDescription", "EdgeNote — Minimalist Edge-Docked Notes")
        .set("InternalName", "edgenote.exe")
        .set("OriginalFilename", "edgenote.exe");
    if let Err(err) = res.compile() {
        panic!("failed to compile Windows icon/version resources: {err}");
    }
}
