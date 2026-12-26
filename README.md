# Arrow

[日本語](README.ja.md)

A **drawing function** for [sss-zine](https://github.com/sosuisen/sss-zine).
It draws one arrow that points to the right. You choose the size of the head, the border, the fill and how round the corners are. The shape and the border can wobble, like a drawing by hand.

## Fields

| Label | Field | Range | Default | Meaning |
| --- | --- | --- | --- | --- |
| Head width | `head_width` | 1 to 10 | 2 | How many times wider the head is than the shaft. The head always has the height of the frame, so a larger value makes the shaft thinner. With 1, the shaft is as wide as the head. |
| Head height | `head_height` | 0.05 to 0.95 | 0.4 | The length of the head, from its base to the tip, as a part of the width of the frame. The rest is the shaft. |
| Corner rounding | `corner_rounding` | 0 to 1 | 0 | How round the corners are. With 0, the corners are sharp. With 1, each corner has the largest arc that fits its sides. Only the five corners that point outward become round. The two inner corners at the base of the head stay sharp. With a head width of 1, the two ends of the head have no side to fit an arc, so they stay sharp too. |
| Border style | `border_style` | `None`, `Solid`, `Dashed`, `Dotted`, `Double` | `None` | The kind of the border. |
| Border width | `border_width` | 0.5 to 10000 | 2 | The largest width of the border, in pixels of the sheet. It is never more than 40% of the narrowest part. The narrowest part is the smallest of three lengths: the thickness of the shaft, the length of the head, and the length of the shaft. |
| Width wobble | `width_wobble` | 0 to 1 | 0 | How much thinner the border can become. With 0, the width does not change. With 1, the thinnest part is 20% of the width. |
| Border color | `border_color` | a color | `000000` | The color of the border. |
| Fill | `fill_style` | `None`, `Solid` | `Solid` | Whether the arrow has a fill. |
| Fill color | `fill_color` | a color | `ffcc00` | The color of the fill. |
| Outline wobble | `wobble` | 0 to 1 | 0 | How much the sides bend. With 0, they are straight. |
| Seed | `seed` | a whole number | a random number | The same seed gives the same wobble. |

- The border style and the fill cannot both be `None`. The app then shows this error at both fields: "The border style and the fill cannot both be None. Choose one of them."
- A `Double` border has two lines. Each line has the width of the border, and the gap has the same width. When the border is wide for the arrow, the inner line turns inside out, and parts of it can leave the arrow. A wobble makes this start earlier. This is a part of the look.
- A `Dashed` or a `Dotted` border always has a dash or a dot at each of the seven corners.
- The arrow always points to the right. Rotate the figure in the app for another direction.

## The size of the frame

The figure is drawn again for the size of its frame.

- **A wide or a tall frame:** Without rounding and wobble, the arrow fills the frame, and the tip is at the middle of the right side. Rounding and wobble pull the tip and the ends of the head back. A wide frame makes the shaft and the head longer. A tall frame makes them thicker. The round corners stay parts of a circle.
- **A large frame:** The border keeps its width. A `Dashed` or a `Dotted` border gets more dashes or dots: up to about 700 dashes, or about 4,000 dots. In a larger frame, the gaps grow, and each dash gets longer.
- **A small frame:** A border that is wider than 40% of the narrowest part becomes that thin.
- **The wobble:** The sides bend by at most 10% of the narrowest part. A sharp tip moves back by more than that. The number of waves around the figure is the same in every frame.

A new figure starts in a frame of 200×100. While you drag a handle, the app stretches the figure. When you let go, the figure is drawn again.

## Build and install

You need [Rust](https://rustup.rs/), installed with rustup.

```
cargo preview           # open a window that draws the arrow
cargo test              # run the tests
cargo wasm              # build and check dist/sosuisen.df-arrow.wasm
./install.sh            # macOS and Linux: copy the plugin file into the app
.\install.ps1           # Windows: copy the plugin file into the app
```

Start sss-zine again after the file is copied.

The rules of a drawing function are in [docs/rules.md](docs/rules.md).

## License

MIT. See [LICENSE](LICENSE).
