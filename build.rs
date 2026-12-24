use std::{env, path::PathBuf, process::Command};

fn main() {
    println!("cargo:rerun-if-changed=assets/icons");
    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("Cargo manifest directory"));
    for path in [
        "version.md",
        "Cargo.toml",
        "Cargo.lock",
        "tools/project_version.py",
        "ui/menu.slint",
        "assets/jellybox-logo.png",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let status = Command::new("python3")
        .arg(root.join("tools/project_version.py"))
        .arg("check")
        .current_dir(root)
        .status()
        .expect("Python 3.11+ is required for the version check");
    assert!(
        status.success(),
        "Version check failed; run tools/project_version.py check"
    );
    #[cfg(feature = "gui")]
    slint_build::compile_with_config(
        "ui/menu.slint",
        slint_build::CompilerConfiguration::new()
            .embed_resources(slint_build::EmbedResourcesKind::EmbedFiles),
    )
    .expect("Slint menu compilation failed");
}
