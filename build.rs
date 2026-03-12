fn main() {
    // println!("cargo:rustc-link-search=native=/usr/lib/x86_64-linux-gnu");
    #[cfg(feature = "static-libseccomp")]
    println!("cargo:rustc-link-lib=static=seccomp");
}
