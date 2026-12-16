//! Uygulama bildirimini (manifest) çalıştırılabilir dosyanın içine gömer.
//!
//! Bildirim, Windows'a iki şey söyler: uygulama güncel Windows sürümleri için yazılmıştır
//! (duvar kâğıdı modundaki katmanlı çocuk pencere bunu ister) ve her ekranın kendi ölçeğini
//! bilir (yüksek çözünürlüklü ekranlarda bulanık görünmez).

fn main() {
    let shader = "src/gfx/shaders/reef_rt.hlsl";
    println!("cargo:rerun-if-changed={shader}");
    println!("cargo:rerun-if-env-changed=DXC");
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    for (profile, entry, name) in [("cs_6_5", "main", "reef.dxil"), ("rootsig_1_1", "REEF_ROOT", "reef.root")] {
        let status = std::process::Command::new(std::env::var_os("DXC").unwrap_or_else(|| "dxc.exe".into()))
            .args(["-T", profile, "-E", entry, "-O3", "-Fo"])
            .arg(output.join(name))
            .arg(shader)
            .status()
            .expect("Set DXC to the Windows SDK dxc.exe path");
        assert!(status.success(), "Failed to compile {shader} ({profile})");
    }
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=build.rs");
    let msvc = std::env::var("CARGO_CFG_TARGET_ENV").map(|v| v == "msvc").unwrap_or(false);
    if msvc {
        println!("cargo:rerun-if-env-changed=RC");
        println!("cargo:rerun-if-changed=Shoals.rc");
        println!("cargo:rerun-if-changed=Moonveil.ico");
        let res = output.join("Shoals.res");
        let status = std::process::Command::new(std::env::var_os("RC").unwrap_or_else(|| "rc.exe".into()))
            .args(["/nologo", "/fo"])
            .arg(&res)
            .arg("Shoals.rc")
            .status()
            .expect("Set RC to the Windows SDK rc.exe path");
        assert!(status.success(), "Could not build Cove's Windows resources");
        println!("cargo:rustc-link-arg-bin=moonveil-shoals={}", res.display());
        let dir = std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR");
        let manifest = std::path::Path::new(&dir).join("app.manifest");
        println!("cargo:rustc-link-arg-bin=moonveil-shoals=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg-bin=moonveil-shoals=/MANIFESTINPUT:{}", manifest.display());
    }
}
