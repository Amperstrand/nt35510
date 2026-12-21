//! Puts `memory.x` where the linker looks for it. `link.x`, from cortex-m-rt,
//! includes it by name; cortex-m-rt's build script cannot see this package's
//! copy, so it is placed in the output directory and that is put on the
//! search path. The same three lines are in embassy's own board templates.
fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();
    std::fs::copy("memory.x", format!("{out_dir}/memory.x")).unwrap();
    println!("cargo:rustc-link-search={out_dir}");
    println!("cargo:rerun-if-changed=memory.x");
}
