use std::{fs, path::Path, process::Command};

fn main() {
    let frontend_dir = "../alarm-map-frontend";
    let wasm_pkg_dir = Path::new(frontend_dir).join("pkg");

    println!("cargo:rerun-if-changed={frontend_dir}");

    // Execute wasm-pack
    let output = Command::new("wasm-pack")
        .args(&[
            "build",
            frontend_dir,
            "--no-typescript",
            "--target",
            "web",
            "--release",
        ])
        .output()
        .expect("Failed to execute wasm-pack. Make sure wasm-pack is installed.");

    if !output.status.success() {
        panic!(
            "wasm-pack build failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    println!("wasm-pack build completed successfully");

    let wasm_pkg_build_dir = Path::new(&std::env::var("OUT_DIR").unwrap()).join("wasm_pkg");
    if wasm_pkg_build_dir.exists() {
        fs::remove_dir_all(&wasm_pkg_build_dir).unwrap();
    }
    fs::create_dir(&wasm_pkg_build_dir).unwrap();

    fs::copy(
        Path::new(frontend_dir).join("index.html"),
        &wasm_pkg_build_dir.join("index.html"),
    )
    .unwrap();
    fs::copy(
        wasm_pkg_dir.join("alarm_map_frontend.js"),
        &wasm_pkg_build_dir.join("alarm_map_frontend.js"),
    )
    .unwrap();
    fs::copy(
        wasm_pkg_dir.join("alarm_map_frontend_bg.wasm"),
        wasm_pkg_build_dir.join("alarm_map_frontend_bg.wasm"),
    )
    .unwrap();

    println!("wasm-pack content copied successfully");
}
