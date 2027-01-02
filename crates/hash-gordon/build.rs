#![doc = include_str!("docs/targets/build.md")]
use std::env;
use std::path::PathBuf;

fn main() -> std::io::Result<()> {
    // WHY: Microsoft's linker takes a resource file as it is, so no resource compiler is needed
    let msvc = env::var("CARGO_CFG_TARGET_ENV").is_ok_and(|one| one == "msvc");
    let Some(out) = env::var_os("OUT_DIR").filter(|_| msvc) else { return Ok(()) };
    let res = PathBuf::from(out).join("icon.res");
    std::fs::write(&res, hash_gordon_core::app_res())?;
    println!("cargo::rustc-link-arg-bins={}", res.display());
    Ok(())
}
