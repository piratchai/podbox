// PodBox — Tauri build script
// Generates the code `tauri::generate_context!()` needs (resources, icons,
// the config snapshot) into OUT_DIR. Without this the binary does not compile.

fn main() {
    tauri_build::build()
}
