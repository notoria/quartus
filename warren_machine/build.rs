use std::env;
use std::path::Path;
use std::process::{self, Command};

#[allow(redundant_semicolons)]
fn main() {
    let out_dir = env::var("OUT_DIR").expect("OUT_DIR");
    // let mut command = &mut Command::new("nasm");
    // command = command.current_dir("src"); // Work around NASM issue?
    // match &*env::var("OPT_LEVEL").expect("OPT_LEVEL") {
    //     "0" => command = command.arg("-Ddebug"),
    //     "1" | "2" | "3" | "s" | "z" => command = command.arg("-Drelease"),
    //     lvl => panic!("unknown opt-level: {:?}", lvl),
    // }
    // // match &*env::var("PROFILE").expect("PROFILE") {
    // //     "debug" => command = command.arg("-Ddebug"),
    // //     "release" => command = command.arg("-Drelease"),
    // //     profile => panic!("unknown profile: {:?}", profile),
    // // }
    // // command = command.arg("-Ddebug");
    // // command = command.arg("-Drelease");
    // command = command.args(&[
    //     "-W+error", //
    //     // "-i", "src", //
    //     "-g", "-F", "dwarf", "-f", "elf64", //
    //     // "src/wm.S", //
    //     "wm.S", //
    // ]);
    // command = command.args(&["-o", &format!("{}/wm.o", out_dir)]);
    // let status = command.status().unwrap();
    let status = Command::new("nasm")
        .current_dir("src") // Work around NASM issue?
        .args(&[
            "-W+error", //
            // "-i", "src", //
            "-g", "-F", "dwarf", "-f", "elf64", //
            // "src/wm.S", //
            "wm.S", //
        ])
        .args(&["-o", &format!("{}/wm.o", out_dir)])
        .status()
        .unwrap();
    if !status.success() {
        process::exit(1)
    }
    let status = Command::new("ar")
        .args(&["crus", "libwm.a", "wm.o"])
        .current_dir(&Path::new(&out_dir))
        .status()
        .unwrap();
    if !status.success() {
        process::exit(1)
    }
    println!("cargo::rustc-link-search=native={}", out_dir);
    println!("cargo::rustc-link-lib=static=wm");
    println!("cargo::rerun-if-changed=src")
}
