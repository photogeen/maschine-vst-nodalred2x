fn main() {
    println!("cargo:rerun-if-changed=target/engine/libnodal.a");
    println!(
        "cargo:rustc-link-search=native={}/target/engine",
        std::env::var("CARGO_MANIFEST_DIR").unwrap()
    );
    println!("cargo:rustc-link-lib=static=nodal");
}
