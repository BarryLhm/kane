fn main() {
    // println!("cargo:rustc-link-search=native=/usr/lib/x86_64-linux-gnu");
    #[cfg(feature = "static-libseccomp")]
    println!("cargo::rustc-link-lib=static=seccomp");
    println!("cargo::rerun-if-changed=src/i18n/gen.sh");
    println!("cargo::rerun-if-changed=src/i18n/lib.sh");
    println!("cargo::rerun-if-changed=src/i18n/rs.template");
    println!("cargo::rerun-if-changed=src/i18n/lang.template");
    println!("cargo::rerun-if-changed=src/i18n/source/");
    if let Ok(x) = std::process::Command::new("src/i18n/gen.sh").status()
        && x.success()
    {
    } else {
        println!("cargo::error=language generation failed");
        std::process::exit(0);
    };
}
