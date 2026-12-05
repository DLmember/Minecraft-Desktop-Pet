fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows")
        || std::env::var("PET_CHECK_ONLY").is_ok()
    {
        return;
    }
    println!("cargo:rerun-if-changed=app.rc");
    println!("cargo:rerun-if-env-changed=CXX");
    println!("cargo:rerun-if-env-changed=AR");
    println!("cargo:rerun-if-env-changed=WINDRES");
    println!("cargo:rerun-if-changed=../assets/github.ico");
    println!("cargo:rerun-if-changed=../assets/github-dark.ico");
    println!("cargo:rerun-if-changed=audio_probe.cpp");
    let out_dir = std::path::PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let audio_obj = out_dir.join("audio-probe.o");
    let audio_lib = out_dir.join("libaudio_probe.a");
    let cxx = std::env::var("CXX").unwrap_or_else(|_| "clang++".into());
    let status = std::process::Command::new(&cxx)
        .args(["-c", "-O2", "-fno-exceptions", "-fno-rtti", "audio_probe.cpp", "-o"])
        .arg(&audio_obj)
        .status()
        .expect("C++ compiler required");
    assert!(status.success());
    let ar = std::env::var("AR").unwrap_or_else(|_| {
        if let Some(prefix) = cxx.strip_suffix("g++") {
            format!("{prefix}ar")
        } else if cxx.contains("clang") {
            "llvm-ar".into()
        } else {
            "ar".into()
        }
    });
    let _ = std::fs::remove_file(&audio_lib);
    let status = std::process::Command::new(&ar)
        .args(["rcs"])
        .arg(&audio_lib)
        .arg(&audio_obj)
        .status()
        .expect("archiver (ar/llvm-ar) required");
    assert!(status.success());
    println!("cargo:rustc-link-search=native={}", out_dir.display());
    println!("cargo:rustc-link-lib=static=audio_probe");
    println!("cargo:rustc-link-lib=ole32");
    println!("cargo:rustc-link-lib=uuid");
    println!("cargo:rustc-link-lib=kernel32");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rerun-if-changed=../assets/icon.ico");
    let out = out_dir.join("app-res.o");
    let status = std::process::Command::new(std::env::var("WINDRES").unwrap_or_else(|_| "windres".into()))
        .args(["--codepage=65001", "-i", "app.rc", "-O", "coff", "-o"])
        .arg(&out)
        .status()
        .expect("windres required");
    assert!(status.success());
    println!("cargo:rustc-link-arg={}", out.display());
}
