#[path = "src/product_version.rs"]
mod product_version;

fn main() {
    let config = std::env::var("TAURI_CONFIG").ok();
    let cargo_version = std::env::var("CARGO_PKG_VERSION").expect("missing CARGO_PKG_VERSION");
    let product_version = product_version::from_config(config.as_deref(), &cargo_version);
    println!("cargo:rustc-env=K_SWITCH_PRODUCT_VERSION={product_version}");
    println!("cargo:rerun-if-env-changed=TAURI_CONFIG");
    println!("cargo:rerun-if-env-changed=K_SWITCH_EXPECTED_PRODUCT_VERSION");
    // tauri-winres seeds the Windows PE string table from CARGO_PKG_VERSION while
    // tauri-build only projects config.version into the numeric DWORDs. Align the
    // strings so a public-release overlay never leaks the candidate revision.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        std::env::set_var("CARGO_PKG_VERSION", &product_version);
    }
    tauri_build::build();

    // Windows: Embed Common Controls v6 manifest for test binaries
    //
    // When running `cargo test`, the generated test executables don't include
    // the standard Tauri application manifest. Without Common Controls v6,
    // `tauri::test` calls fail with STATUS_ENTRYPOINT_NOT_FOUND.
    //
    // This workaround:
    // 1. Embeds the manifest into test binaries via /MANIFEST:EMBED
    // 2. Uses /MANIFEST:NO for the main binary to avoid duplicate resources
    //    (Tauri already handles manifest embedding for the app binary)
    #[cfg(target_os = "windows")]
    {
        let manifest_path = std::path::PathBuf::from(
            std::env::var("CARGO_MANIFEST_DIR").expect("missing CARGO_MANIFEST_DIR"),
        )
        .join("common-controls.manifest");
        let manifest_arg = format!("/MANIFESTINPUT:{}", manifest_path.display());

        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg={}", manifest_arg);
        // Avoid duplicate manifest resources in binary builds.
        println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
        println!("cargo:rerun-if-changed={}", manifest_path.display());
    }
}
