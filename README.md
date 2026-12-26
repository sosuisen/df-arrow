# Drawing function template

[日本語](README.ja.md)

A template for a **drawing function** of [sss-zine](https://github.com/sosuisen/sss-zine).
A drawing function is a plugin. It takes a few values from the user and returns a figure as SVG.
You write it in Rust. The plugin file is a WebAssembly file.

The template has one sample: a star. Change it into your own drawing function.

## What you need

- [Rust](https://rustup.rs/), installed with rustup. rustup installs the right version and the WebAssembly target by itself when you first run cargo here.
- Git.
- On Windows: the C++ build tools of Visual Studio. The installer of Rust tells you how to get them.
- On Linux, for the preview: the libraries that Skia needs. On Ubuntu:

  ```
  sudo apt-get install libfontconfig1-dev libfreetype-dev libegl-dev libgl-dev libgles-dev libwayland-dev
  ```

## Start

1. Clone the template into a folder with the name of your drawing function. Write that name in place of `<name>`.

   ```
   git clone https://github.com/sosuisen/drawing-function-template.git <name>
   cd <name>
   ```

   Then give the template the remote name `template`.

   ```
   git remote rename origin template
   ```

   On GitHub, make a new empty repository for your drawing function. Do not add a README, a `.gitignore` or a license there: the repository must have no commits.
   Write its URL in place of `<url>`.

   ```
   git remote add origin <url>
   ```

   Before you push, open `src/lib.rs` and change `namespace = "sosuisen"` to the owner of your repository, in lower case. Commit the change.
   The checks on GitHub fail with the namespace of the sample. "The namespace and the Releases" tells more.

   ```
   git commit -am "chore: set the namespace"
   git push -u origin main
   ```

   Do not fork.
   One account can fork a repository only once, so a fork gives you only one drawing function.
   A clone keeps the history. "Taking in updates of the template" tells how to get the later changes.

2. Open the preview of the sample.

   ```
   cargo preview
   ```

   A window opens. The fields are on the right, and the picture is on the left.
   When you change a value, the picture is drawn again.
   Beside the label of a number, you see its range.
   Press "Japanese" under "Language" to see the labels and the messages in Japanese, and "English" to go back.
   The line around the picture is its frame. Press "Free size" and drag the handles on the right side, the bottom side and the bottom right corner of the frame. The size of the frame shows under it.
   With "Keep the ratio", the preview passes no frame size to your drawing function. With "Free size", it passes the size of that frame. Each time you choose "Free size", the frame starts as large as the drawing area. The window does not change it, unless the drawing area becomes smaller than the frame.
   The outline of the sample star keeps its width when the frame changes.

3. Change `src/lib.rs` into your own drawing function. Close the preview and run `cargo preview` again to see it.
4. In `Cargo.toml`, change the `[package]` part: the name, the version, the authors and the license.
5. Build the plugin file.

   ```
   cargo wasm
   ```

   It builds `dist/<namespace>.<name>.wasm` and checks it in the same way as the app runs it.
   It also draws the default values in four frame sizes: 1×1, 16384×1, 1×16384 and 16384×16384. It fails when one of them fails.
   When a check fails, it tells you which one, and it writes no file.
   The first run takes a few minutes.

6. Copy the plugin file into the plugin folder of sss-zine.
   There are two ways.

   To copy it from the preview window, press **Export** at the top of the right column.
   The preview runs `cargo wasm` and copies the file into `.sss-zine/drawing-functions` in your home folder.
   Write a subfolder in the entry at the left of the button to copy the file under it. The folder of the destination is shown under the entry.
   When it ends, the window shows the place of the copied file, or the reason of the failure. The output of `cargo wasm` goes to the terminal that started the preview.

   To copy it from a terminal, use the script.

   ```
   ./install.sh            # macOS and Linux
   .\install.ps1           # Windows
   ```

   The script runs `cargo wasm` and copies the file into `.sss-zine/drawing-functions` in your home folder.
   Give a subfolder to choose the place in the menu of the app:

   ```
   ./install.sh shapes/stars
   ```

   The subfolder is a place under the plugin folder, with `/` between the names.
   The scripts refuse a name with `..`, `\` or `:`, and a name that starts with `/` or `-`.

   If Windows does not let the script run, start it like this:

   ```
   powershell -ExecutionPolicy Bypass -File .\install.ps1 shapes/stars
   ```

   Start sss-zine again. Your drawing function is in the menu that adds a figure.

## The namespace and the Releases

`namespace` in `src/lib.rs` tells your plugins from the plugins of other people.
Write the owner of your GitHub repository there, in lower case: your account name, or the name of your organization.
It has 1 to 39 characters: lower-case letters, digits and `-`. It does not start or end with `-`.
The sample has `sosuisen`. Change it before your first push, as "Start" tells.

The namespace is a part of the name of the plugin file: `<namespace>.<name>.wasm`.
So two plugins with the same package name, from two authors, can be in one plugin folder.

`.github/workflows/ci.yml` uses the namespace in two ways.

- On a pull request and on a push to `main`, `cargo wasm` fails when the namespace is not the owner of the repository.
- After a push to `main`, it puts the plugin file on a GitHub Release of your repository. People can download the file from there.

There is one Release for each plugin version. Its tag is `v<plugin version>`: `v1`, `v2` and so on.

- Each push to `main` deletes the Release and the tag of the present plugin version, and makes them again at the pushed commit. For a short time, that Release is missing.
- When you raise `plugin_version`, the next push makes a new Release. The Releases of the older plugin versions stay.
- A change of documents only does not start the workflow.
- People who watch the Releases of your repository may get a notice at each push.
- When two pushes come close together, the run of the older commit does not replace the Release of the newer one.
- It does not work in a repository with immutable releases. There, GitHub does not let the tag of a deleted Release be used again.

You may delete the workflow and give your plugin file to people in your own way. Then nothing checks your namespace.

## What you change, and what you do not

| Place | You | What it is |
| --- | --- | --- |
| `src/` | change | Your drawing function. Write all your code here. |
| `[package]` in `Cargo.toml` | change | The name, the version, the authors and the license of your plugin. |
| `README.md`, `README.ja.md`, `LICENSE` | change | Write them again for your plugin. |
| The rest of `Cargo.toml` | do not change | The SDK, the library and the two commands. There are two exceptions. You may add your own dependencies at the marked place. `rev` changes in the way that `docs/rules.md` tells. |
| `Cargo.lock` | do not change by hand | cargo writes it. Keep it in Git. |
| `tools/` | do not change | The small programs that `cargo preview` and `cargo wasm` run. |
| `.cargo/config.toml`, `rust-toolchain.toml` | do not change | The two commands and the Rust version. |
| `install.sh`, `install.ps1` | do not change | The scripts that copy the plugin file. |
| `.github/workflows/ci.yml` | do not change | The checks that GitHub runs for your repository, and the Release of the plugin file. |
| `docs/rules.md`, `docs/rules.ja.md` | do not change | The rules. Read them. |
| `AGENTS.md` | may add to | The instructions for a coding agent. You may add your own notes at the end. |

A file that you do not change says so at its top.

## The frame size

In the app, a figure has a frame. The user changes the size of the frame with the handles.
The app stretches the SVG of your drawing function to the frame. It does not keep the ratio.

The app passes the size of the frame to your drawing function. So you can draw for the frame.

```rust
impl Draw for Star {
    // No frame: choose the size and the shape yourself.
    fn draw(&self) -> Result<String, Invalid> { ... }

    // You may leave this out. The app then stretches the SVG of `draw`.
    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> { ... }
}
```

- `frame.width()` and `frame.height()` are `f64` numbers from 1 to 16384, in pixels of the sheet. They may have fractions.
- `frame.aspect_ratio()` is the width divided by the height.
- An SVG with the size of the frame keeps the width of a line. An SVG with the ratio of the frame keeps a circle round.
- Every frame size from 1 to 16384 must draw. A frame size must never be the reason of an error.

The app calls your drawing function at these times.

- When the user adds a figure, it calls twice. First `draw`, without a frame. The app makes the frame from this SVG. Then `draw_in_frame` with the size of that frame.
- When the user changes a value, it calls `draw_in_frame` with the size of the frame.
- When the user lets go of a resize handle and the size differs, it calls `draw_in_frame` once with the new size.

[docs/rules.md](docs/rules.md) has all the rules of the frame size.

## Work with a coding agent

`AGENTS.md` tells a coding agent how to work in this repository.
The agent asks you what figure you want to draw and which values the user should change. Then it reads the rules and writes the code. It also writes `README.md` and `README.ja.md` again as the specification of your drawing function: what it draws, the label, the range, the default and the meaning of each field, and how the figure changes with the frame size.
You look at the result with `cargo preview`.

## The rules

Read [docs/rules.md](docs/rules.md) before you give your plugin to other people.
It tells what a drawing function must do, what the app refuses, and what the two commands check.

## Taking in updates of the template

The template changes when the API of drawing functions or the rules change.
The most important part is the `rev` of the SDK in `Cargo.toml`. A plugin that was built with an old SDK may not load in a newer app.
So take in the updates of the template from time to time.

### Whose file is it

In a merge, a file may have a conflict. This table tells which version to take.

| File | Whose | In a conflict |
| --- | --- | --- |
| `docs/rules.md`, `docs/rules.ja.md` | the template's | Take the version of the template. |
| `AGENTS.md` | the template's | Take the version of the template. Then write your own notes again at its end, if you had some. |
| `.github/workflows/ci.yml` | the template's | Take the version of the template. |
| `tools/`, `.cargo/config.toml`, `rust-toolchain.toml` | the template's | Take the version of the template. |
| `install.sh`, `install.ps1`, `.gitignore` | the template's | Take the version of the template. |
| `src/` | yours | Keep your version. |
| `README.md`, `README.ja.md` | yours | Keep your version. |
| `LICENSE` | yours | Keep your version. |
| `Cargo.toml` | shared | Edit it by hand. Keep your `[package]` part and your own dependencies at the marked place. Take the rest from the template, with the three `rev` values. |
| `Cargo.lock` | cargo's | Do not merge it by hand. Take either side, and run `cargo check`. cargo writes it again. |

In a merge, `--theirs` is the template and `--ours` is your repository.

```
git checkout --theirs <file>    # take the version of the template
git checkout --ours <file>      # keep your version
git add <file>
```

### The steps

Your repository shares its history with the template, because it started as a clone. Commit your own changes first.

```
git fetch template
git merge template/main
```

Most files merge by themselves.
A conflict in `src/lib.rs` or in a README file means that the template changed its sample. Keep your version.
Resolve the other conflicts by the table. Then run `git add` for each file and `git commit`.

After the merge, run the checks. They are the checks of the CI.

```
cargo fmt --check
cargo clippy --all-targets --features preview,wasm -- -D warnings
cargo test
cargo build --features preview --bin drawing-function-preview
cargo wasm
```

When the build or `cargo wasm` fails after the update, the API changed. Read what changed in [docs/rules.md](docs/rules.md) and fix your drawing function.

## License

MIT. See [LICENSE](LICENSE). Change it for your own plugin if you want another license.
