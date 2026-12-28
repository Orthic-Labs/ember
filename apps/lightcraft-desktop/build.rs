#[cfg(any(target_os = "macos", target_os = "windows"))]
fn main() {
    // A plain check or test must not require the AV1 worker; a release build packs it.
    rightkit_build_script::tauri::relax_dev_sidecars(tauri_build::is_dev());
    tauri_build::build();
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
fn main() {}
