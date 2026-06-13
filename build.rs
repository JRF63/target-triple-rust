use std::env;

fn main() {
    let old = make_triple();
    let new = env::var("TARGET").unwrap();

    println!("cargo:warning=--- Target triple: {}, {}", old, new);
}

fn make_triple() -> String {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let vendor = env::var("CARGO_CFG_TARGET_VENDOR").unwrap_or_else(|_| "unknown".to_string());
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let env_str = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();

    if env_str.is_empty() {
        format!("{}-{}-{}", arch, vendor, os)
    } else {
        format!("{}-{}-{}-{}", arch, vendor, os, env_str)
    }
}
