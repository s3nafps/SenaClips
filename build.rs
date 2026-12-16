fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    if std::env::var("TARGET").unwrap() == "x86_64-pc-windows-gnu" {
        let out = format!("{}/icon.o", std::env::var("OUT_DIR").unwrap());
        assert!(std::process::Command::new("x86_64-w64-mingw32-windres")
            .args(["-i", "icon.rc", "-O", "coff", "-o", &out])
            .status()
            .unwrap()
            .success());
        println!("cargo:rustc-link-arg-bin=senaclips={out}");
    }
}
