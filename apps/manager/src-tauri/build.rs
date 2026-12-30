use std::path::Path;

fn main() {
    // A changed icon is built in again; without `brand/` there is nothing to watch there.
    for icons in ["icons", "../../../brand/manager"] {
        if Path::new(icons).exists() {
            println!("cargo:rerun-if-changed={icons}");
        }
    }
    tauri_build::build();
}
