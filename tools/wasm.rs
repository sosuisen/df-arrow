// Do not change this file. `cargo wasm` runs it.

use std::process::ExitCode;

fn main() -> ExitCode {
    drawing_function_build::run(env!("CARGO_MANIFEST_DIR"), env!("CARGO_PKG_NAME"))
}
