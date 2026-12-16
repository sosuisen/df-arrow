# The rules of a drawing function

[日本語](rules.ja.md)

This document tells what the author of a drawing function must follow.
Do not change this file in your own repository. It is here for you to read.

The source of these rules is the API document of sss-zine:
<https://github.com/sosuisen/sss-zine/blob/bb2eac416b1b651aaf1dd719108bba5df5e7506b/docs/drawing-function-api.md> (in Japanese).
This document takes from it the rules that matter to an author.
It was taken from commit `bb2eac4` of sss-zine.
When the two differ, the API document is right.
The amount of an image in "The drawing amount" is not in that API document yet. It was taken from ADR 016 of sss-zine, which the app will follow.

## Words

- The **app** is sss-zine.
- A **field** is one value that the user gives, such as the number of points. The app shows one entry for each field.
- The **definition** is the name, the description, the plugin version and the fields of your drawing function.
- A **validation error** is the answer of your drawing function when it cannot draw with the given values.

## What you change, and what you do not

| Place | You | What it is |
| --- | --- | --- |
| `src/` | change | Your drawing function. Write all your code here. |
| `[package]` in `Cargo.toml` | change | The name, the version, the authors and the license of your plugin. |
| `README.md`, `README.ja.md`, `LICENSE` | change | Write them again for your plugin. |
| The rest of `Cargo.toml` | do not change | The SDK, the library and the two commands. There are two exceptions. You may add your own dependencies at the marked place. `rev` changes in the way of "Move to a newer SDK". |
| `Cargo.lock` | do not change by hand | cargo writes it. Keep it in Git. |
| `tools/` | do not change | The small programs that `cargo preview` and `cargo wasm` run. |
| `.cargo/config.toml`, `rust-toolchain.toml` | do not change | The two commands and the Rust version. |
| `install.sh`, `install.ps1` | do not change | The scripts that copy the plugin file. |
| `.github/workflows/ci.yml` | do not change | The checks that GitHub runs for your repository. |
| `docs/rules.md`, `docs/rules.ja.md` | do not change | The rules. |
| `AGENTS.md` | may add to | The instructions for a coding agent. |

A dependency of your own becomes a part of the plugin file. It must build for `wasm32-unknown-unknown`, and it cannot read files, the network, the clock or the random numbers of the system.

## The definition

You write the definition with attributes on a struct.

```rust
#[derive(Arguments)]
#[drawing_function(name = "Star", description = "Draws a star.", plugin_version = 1)]
pub struct Star {
    #[field(label = "Points", min = 3, max = 20, default = 5)]
    points: i32,
    #[field(label = "Outline", default = Outline::None)]
    outline: Outline,
    #[field(label = "Color", default = "ffcc00ff")]
    fill: Color,
    #[field(label = "Seed")]
    seed: Seed,
}

#[derive(Choice)]
enum Outline {
    #[label("None")]
    None,
    #[label("Thin")]
    Thin,
}
```

- `name` is what the user reads in the menu. It must not be empty.
- `description` is one or two sentences for the user. You may leave it out.
- `plugin_version` is a whole number, 1 or more. See "The plugin version".
- The struct must be `pub`. Call `export!(Star);` once, at the root of `src/lib.rs`. Do not name the struct `DrawingFunction`: the SDK uses this name.
- The fields of the struct are the fields of the drawing function, in the same order. The app shows them from top to bottom in this order.
- `label` is what the user reads beside the entry. It must not be empty.
- The name of a field is the name of the Rust field. The app keeps the values of a saved figure by these names. `#[field(name = "...")]` gives another name.
- The value of a choice is the name of the variant. The app keeps the choice of a saved figure by this name. `#[value("...")]` gives another value.
- So do not change the name of a field or of a variant of a plugin that people already use. Change the label instead.
- Write the texts in the language of your users.

### The types of a field

| Rust type | Entry in the app | Attributes | The value |
| --- | --- | --- | --- |
| `i32` | a whole number | `min`, `max`, `default` | From `min` to `max`. |
| `f64` | a number | `min`, `max`, `default` | From `min` to `max`. Never infinite, never NaN. |
| an enum with `#[derive(Choice)]` | one of a list | `default`, a variant of the enum | One of the variants. Each variant has `#[label("...")]`. |
| `Color` | a color | `default`, 8 hex digits | Red, green, blue and opacity, two digits each, without `#`. `ff0000ff` is red. `ff000080` is red with half opacity. |
| `Seed` | a whole number and a button for a random one | `default`, may be left out | Any `u32`. Without a default, the app puts a random value. |

- `min` must not be above `max`. `default` must be from `min` to `max`.
- A choice needs at least one variant.
- The code does not compile when the definition breaks one of these rules.

### Four things that the compiler does not catch

1. Take the name of a field for a validation error from `FIELD` of **your own** struct: `Self::FIELD.points`. The `FIELD` of another struct compiles too, and the error then goes to a wrong name.
2. Do not give the names `Color` and `Seed` to your own types. The derive knows a type by its name, so your own `Color` becomes a color field.
3. `min`, `max` and `default` of a number take only a plain number, such as `3`, `-1` or `0.5`. A constant or an expression does not compile.
4. If you write `Choice` by hand and not with the derive, nothing checks its items when the code compiles. `cargo wasm` checks them.

## The drawing function

```rust
impl Draw for Star {
    fn draw(&self) -> Result<String, Invalid> {
        // return the SVG, or a validation error
    }
}
```

- **The same values must always give the same SVG.** The app saves the values, not the picture, and it may draw the figure again later.
- Make every random number from the `Seed` field. Do not use the clock. A plugin cannot read files, the network or the time.
- Return a validation error only for a rule that the definition cannot say. The usual case is a rule between two fields. The app already keeps each value inside its own `min` and `max`.
  - `Invalid::field(Self::FIELD.points, "message")` is an error of one field. The app shows it beside that entry.
  - `Invalid::general("message")` is an error of no field.
  - `.and(...)` joins two errors.
- **The default values must draw.** The app adds a new figure with the defaults. `cargo wasm` fails when the defaults give a validation error.
- Do not panic. A panic is a failed call in the app.

## The SVG

The app draws the SVG with the Skia library. Skia does not draw everything that a browser draws.

- The root element `<svg>` needs `width` and `height`: plain numbers above 0, without a unit.
- The root element needs a `viewBox`. Without it, the figure does not stretch.
- **The app does not keep the ratio of the picture.** It stretches the `viewBox` to the frame of the figure, and the user can give the frame any shape. `preserveAspectRatio` is not read. The preview keeps the ratio at first. Press "Stretch to the window" in the preview, and look at your picture in a wide and in a tall window.
- Files and URLs outside the SVG are not read. An image inside the SVG, as a `data:` URL, is drawn by the app. The preview does not draw it yet.
- Do not write a coordinate that is infinite or NaN. Take care when you divide by a value of the user.

Skia does not draw these. They are not errors; they are only missing in the picture.

- `<text>`. Write letters as paths.
- The `<style>` element. Write `fill="..."` or `style="..."` on each element.
- `<use href="...">`. Write `xlink:href`, and write `xmlns:xlink="http://www.w3.org/1999/xlink"` on the root element.
- Markers (`<marker>`) and `<symbol>`.

When two elements have the same `id`, a reference goes to the later one.

## The limits

The app refuses a plugin or a picture that goes over one of these.

| What | Limit |
| --- | --- |
| The work of one call of the drawing function (the "fuel" of the WebAssembly engine) | 100,000,000 |
| The memory of one call | 64MiB |
| The length of the SVG | 1MiB |
| The depth of the elements of the SVG. The root is 1 | 100 |
| The drawing amount of the SVG. See the next section | 100,000 |
| The number of fields | 64 |
| The number of variants of one choice | 256 |
| The number of validation errors of one call | 64 |
| The length of a name, a label, a value, a message, and of `name` and `description` | 1KiB |

## The drawing amount

This matters when your SVG uses `<use>`, clip paths, masks, filters, patterns, gradients or images.

The app, the preview and `cargo wasm` check it.

**One part is not checked yet: the amount of an image.** Today, an image counts as 1. The rule below is decided, and it comes with a newer `rev` of the SDK. Follow it now, so that your plugin still works then.

A short SVG can take very long to draw.
One `<use>` draws another element again. When that element is a group of more `<use>`, the numbers multiply.
So the app does not only look at the length of the SVG.
It counts the **drawing amount**. This is an estimate of the time to draw. A plain element, such as a `<rect>` or a `<path>`, is 1.
The app does not draw an SVG whose drawing amount is above 100,000.

The count goes like this.

| What you write | What it adds |
| --- | --- |
| An element | 1, and the amounts of its children. |
| An element inside `<defs>`, `<clipPath>`, `<mask>`, `<pattern>`, `<filter>` or a gradient | Nothing where it is written. It counts each time it is used. |
| `<use>` | The whole amount of the element that it refers to, each time. |
| `clip-path` | 40 times the amount of the `<clipPath>`, each time. |
| `mask` | The amount of the `<mask>` and 1,000, each time. |
| `filter` | The amount of the `<filter>` and 1,000, each time. |
| `fill` or `stroke` with a `<pattern>` or a gradient | The amount of the `<pattern>` or of the gradient, times the amount of the element that uses it. A gradient with two stops is 3. |
| An image as a `data:` URL | Not yet checked: the number of its pixels divided by 400 and rounded up, each time it is drawn. |

What this means for you:

- An SVG of ordinary shapes without these features does not reach the limit. The length limit comes first.
- Put a gradient or a pattern on single shapes. On a group, it counts once for every element of the group.
- Count the copies. Take a group of ten shapes. Use it ten times in a second group. Use the second group ten times. That is already more than 1,000.
- You can use filters and masks **99 times** in one SVG, all together. An element with a filter and a mask counts twice.
- With a clip path, the amount of the `<clipPath>` times the number of elements that use it must stay below about 2,500.
- All the images of one SVG can have about 40 million pixels together, counted each time an image is drawn. That is two drawings of a 4096×4096 image, 38 of a 1024×1024 image, or about 600 of a 256×256 image.
- The app will read the size of PNG, JPEG, WebP, GIF and BMP images. Any other `data:` value will count as a 4096×4096 image. An image above 4096×4096 pixels will not be drawn.
- A reference that comes back to itself, and a chain of more than 100 references, are refused.
- The count is an estimate on the safe side. It may refuse an SVG that would in fact draw fast.

## The plugin version

- Raise `plugin_version` by 1 when you change a plugin that people already use, in one of these ways: you change the fields, or the same values give another SVG, or you change when you return a validation error.
- While only you use the plugin, you do not need to raise it.
- Fields change when you change their number, order, names, labels, types, limits or defaults.
- The app saves the plugin version with each figure. A figure that was made with an older version asks your plugin for that version.
- With this template, your plugin answers only its present version. A figure of an older version shows that it is not compatible, and the user cannot change its values. So raise the version only when you must.

## What the two commands check

| Check | `cargo preview` | `cargo wasm` |
| --- | --- | --- |
| The definition follows the rules | yes | yes |
| The SVG has `width` and `height`, and is inside the length and depth limits | yes, for the values on screen | yes, for the sets below |
| Skia can draw the SVG | yes, you see it | no |
| Validation errors and panics | shows them | fails on a panic |
| Fuel and memory limits | no | yes |
| The drawing amount, without the amount of an image | yes, for the values on screen | yes, for the sets below |
| The plugin file loads in the host of the app | no | yes |

`cargo wasm` calls your drawing function with these sets of values:

- Every field at its default.
- One field changed and the rest at their defaults. Each number goes to its `min` and to its `max`. Each choice goes to every variant.

A color field stays at its default. A seed field stays at its default, or at 0 when it has none.

Nothing checks these. You must look yourself.

- Values that only fail together. `cargo wasm` changes one field at a time.
- That the same values always give the same SVG.
- How the picture looks, also when it is stretched.
- That you raised the plugin version.

## Move to a newer SDK

`Cargo.toml` names one commit of sss-zine three times, as `rev`.
To move to a newer SDK, change the three `rev` values to the same new commit, and run `cargo test` and `cargo wasm`.
Keep the three values the same.
The [template repository](https://github.com/sosuisen/drawing-function-template) always has a `rev` that works.
