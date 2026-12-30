fn main() {
    // The icon is compiled into the program, but tauri-build does not notice
    // when it changes.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
