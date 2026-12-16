# Instructions for coding agents

This repository makes one **drawing function** for the app sss-zine.
A drawing function is a plugin written in Rust. It takes a few values from the user of the app and returns a figure as an SVG text.
You help the developer of this repository to write it.

## Before you write code

1. Read `docs/rules.md` from start to end. It is the specification. Everything that the app refuses is in it. A Japanese copy is in `docs/rules.ja.md`.
2. Read `src/lib.rs`. It is a working sample, a star. It shows the shape of the code.
3. Ask the developer these questions, and wait for the answers. Do not guess.
   - **What figure do you want to draw?** Ask for a description, or for a sketch or an example picture.
   - **Which values should the user of the app be able to change?** For each value, ask for its meaning, its type, its smallest and largest value, and its default.
   - **Is there anything random in the figure?** If yes, it needs a seed field.
   - **Are there values that do not work together?** These become validation errors.
   - **What are the name and the description that the user of the app reads, and in which language?** The labels and the error messages are in the same language.
   - **What is the name of the plugin file?** It is the package name in `Cargo.toml`. Ask also for the authors and the license of `[package]`.
   - **How should the figure look when the user makes it wide or tall?** The app stretches the picture and does not keep its ratio.
4. Tell the developer the fields that you plan, as a table: label, type, range and default. Start to write code after the developer agrees.

When the developer speaks another language than English, ask and answer in that language.

## How to map the answers to fields

| The value is | Use | Notes |
| --- | --- | --- |
| a count, a whole number | `i32` | with `min`, `max`, `default` |
| a size, a ratio, an angle | `f64` | with `min`, `max`, `default` |
| one of a few named kinds | an enum with `#[derive(Choice)]` | one `#[label("...")]` for each variant |
| a color | `Color` | 8 hex digits: red, green, blue, opacity |
| a random look | `Seed` | make all random numbers from it |

There is no text field and no on/off field. For on/off, use a choice with two variants.

## Rules that you must not break

These are the ones that agents break most. `docs/rules.md` has all of them.

- Write code only in `src/`. Do not change `tools/`, `.cargo/config.toml`, `rust-toolchain.toml`, `install.sh`, `install.ps1`, `.github/`, `docs/`, or the part of `Cargo.toml` below the line that says so.
- Try to work without a new dependency. If you need one, ask the developer first. Then add it only at the marked place under `[dependencies]` in `Cargo.toml`. It must build for `wasm32-unknown-unknown`. A plugin cannot read files, the network, the clock or the random numbers of the system.
- The same values must always give the same SVG. Make random numbers only from the `Seed` field.
- The default values must draw a figure. They must not give a validation error.
- The root `<svg>` needs `width`, `height` and `viewBox`.
- The app draws with Skia. Do not use `<text>`, a `<style>` element, markers or `<symbol>`. Write `xlink:href` on `<use>`, never a plain `href`.
- Keep the SVG small. Its length must stay under 1MiB and its **drawing amount** under 100,000. Read "The drawing amount" in `docs/rules.md` before you use `<use>`, clip paths, masks, filters, patterns, gradients or images. Draw plain paths when you can. No command checks the drawing amount yet, so count it yourself and tell the developer the number.
- Keep the work of one call small. A call that runs too long or uses more than 64MiB fails in the app. Do not write loops whose length depends on a value without a `max`.
- Do not panic. Do not use `unwrap` on a value that can fail with the values of the user.
- Do not write a coordinate that is infinite or NaN into the SVG. Check every division by a value of the user.
- Do not name the arguments struct `DrawingFunction`.
- Take the name for `Invalid::field` from `Self::FIELD` of the arguments struct.
- Do not name your own types `Color` or `Seed`.
- When people already use the plugin, do not change the name of a field or of a choice variant, and raise `plugin_version` by 1 when you change the fields or the picture. Ask the developer whether the plugin is already in use.

## How to check your work

Run these, in this order, and fix what they report.

```
cargo fmt
cargo test
cargo wasm
```

- Write tests in `src/` for what the developer asked: the number of shapes, the validation errors, and that the same values give the same SVG.
- `cargo wasm` builds the plugin file and runs it in the same way as the app. It must pass before you say that the work is done. The first run takes a few minutes.
- `cargo preview` opens a window. You cannot look at it, so ask the developer to run it and to tell you what the picture looks like. Ask them to try the smallest and the largest values. Ask them to press "Stretch to the window" and to try a wide and a tall window.
- `cargo wasm` changes one field at a time. Think about values that only fail together, and test them yourself.

When you are done, tell the developer what you made, which checks passed, and what you could not check. Do not run `install.sh` or `install.ps1` unless the developer asks: they copy a file into the folder of the app.
