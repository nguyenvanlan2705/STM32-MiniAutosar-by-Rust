use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is not set"));
    let stm32f411 = env::var_os("CARGO_FEATURE_STM32F411").is_some();
    let stm32f407 = env::var_os("CARGO_FEATURE_STM32F407").is_some();

    let memory: &[u8] = match (stm32f411, stm32f407) {
        (true, false) => include_bytes!("memory_stm32f411.x"),
        (false, true) => include_bytes!("memory_stm32f407.x"),
        (false, false) => {
            panic!("No MCU variant selected. Enable either `stm32f411` or `stm32f407`");
        }
        (true, true) => {
            panic!("Multiple MCU variants selected. Enable only one of `stm32f411` or `stm32f407`");
        }
    };

    // link.x always includes a file named memory.x, so expose the selected
    // variant under that common name in Cargo's output directory.
    fs::write(out.join("memory.x"), memory).expect("failed to write memory.x");
    fs::write(out.join("link.x"), include_bytes!("link.x")).expect("failed to write link.x");

    println!("cargo:rustc-link-search={}", out.display());

    println!("cargo:rerun-if-changed=memory_stm32f411.x");
    println!("cargo:rerun-if-changed=memory_stm32f407.x");
    println!("cargo:rerun-if-changed=link.x");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_STM32F411");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_STM32F407");

    println!("cargo:rustc-link-arg=-Tlink.x");
}
