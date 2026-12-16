// Do not change this file. `cargo preview` runs it.

fn main() {
    drawing_function_preview::run_in::<plugin::DrawingFunction>(
        env!("CARGO_MANIFEST_DIR"),
        env!("CARGO_PKG_NAME"),
    );
}
