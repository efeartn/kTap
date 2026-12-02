fn main() {
    #[cfg(target_os = "windows")]
    {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        println!("cargo:rerun-if-changed=assets/ktap.manifest");

        let mut res = winres::WindowsResource::new();
        res.set_icon_with_id("assets/icon.ico", "1");
        res.set_manifest_file("assets/ktap.manifest");
        res.set("ProductName", "kTap");
        res.set(
            "FileDescription",
            "kTap — Open-Source Keyboard & Macro Sequence Studio",
        );
        res.set("CompanyName", "kTap Open Source");
        res.set(
            "LegalCopyright",
            "Copyright (C) 2026 kTap Contributors (GPL-3.0-or-later)",
        );
        res.set("OriginalFilename", "kTap.exe");
        res.set("InternalName", "ktap");
        let pkg_ver = env!("CARGO_PKG_VERSION")
            .split(['-', '+'])
            .next()
            .unwrap_or("1.0.0");
        let win_ver = format!("{pkg_ver}.0");
        res.set("FileVersion", &win_ver);
        res.set("ProductVersion", &win_ver);
        res.compile().expect("failed to compile Windows resources");

        // `winres` emits `rustc-link-lib=static=resource`, which GNU `ld` drops because
        // no Rust symbol references the `.rsrc` section. Link `resource.o` explicitly into `ktap`.
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu") {
            if let Ok(out_dir) = std::env::var("OUT_DIR") {
                let res_obj = std::path::PathBuf::from(out_dir).join("resource.o");
                if res_obj.is_file() {
                    println!("cargo:rustc-link-arg-bin=ktap={}", res_obj.display());
                }
            }
        }
    }
}
