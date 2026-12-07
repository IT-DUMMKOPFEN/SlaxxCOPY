fn main() {
    // Windows: the app asks for administrator rights at start (needed for raw disk access)
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("windows-app-manifest.xml"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows)).expect("failed to run build script");
}
