//! A sample drawing function: a star.
//!
//! Change this file into your own drawing function. Write all your code in `src/`.
//! The rules are in docs/rules.md.

use std::f64::consts::TAU;
use std::fmt::Write;

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Frame, Invalid, Message, Seed, export};

// The fields of this struct are the fields that the app shows, in this order.
// `name` and `description` are what a user of the app reads.
// Give the name, the description and each label in English and in Japanese.
// The app shows the one of its language.
// Raise `plugin_version` when you change the fields or the picture of a
// plugin that people already use.
// `namespace` tells your plugins from those of other people. Write the owner
// of your GitHub repository, in lower case.
#[derive(Arguments)]
#[drawing_function(
    namespace = "sosuisen",
    name(en = "Star", ja = "星"),
    description(
        en = "Draws a star. Choose the number of its points.",
        ja = "星を描きます。頂点の数を選べます。"
    ),
    plugin_version = 1
)]
pub struct Star {
    #[field(label(en = "Points", ja = "頂点の数"), min = 3, max = 20, default = 5)]
    points: i32,
    #[field(
        label(en = "Depth", ja = "へこみ"),
        min = 0.1,
        max = 0.9,
        default = 0.5
    )]
    depth: f64,
    #[field(label(en = "Outline", ja = "線"), default = Outline::None)]
    outline: Outline,
    #[field(label(en = "Color", ja = "色"), default = "ffcc00")]
    fill: Color,
    #[field(
        label(en = "Wobble", ja = "ゆらぎ"),
        min = 0.0,
        max = 1.0,
        default = 0.0
    )]
    wobble: f64,
    #[field(label(en = "Seed", ja = "シード"), default = 1)]
    seed: Seed,
}

#[derive(Clone, Copy, PartialEq, Eq, Choice)]
enum Outline {
    #[label(en = "None", ja = "なし")]
    None,
    #[label(en = "Thin", ja = "細い")]
    Thin,
    #[label(en = "Thick", ja = "太い")]
    Thick,
}

// The width and the height of the picture when the app gives no frame.
const SIZE: f64 = 100.;
// How far a point is from the center, as a part of the width or the height.
const REACH: f64 = 0.46;

impl Draw for Star {
    // The app calls `draw` when the figure has no frame yet. Choose the size
    // of the picture yourself.
    fn draw(&self) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(SIZE, SIZE))
    }

    // The app calls `draw_in_frame` when the figure has a frame. You may
    // leave it out: the app then stretches the picture of `draw` to the frame.
    //
    // This star fills the frame, and its outline keeps its width. The SVG has
    // the size of the frame, so 1 in the SVG is one pixel of the sheet.
    // A frame is from 1 to 16384 wide and high. No frame may be a reason to
    // return an error.
    fn draw_in_frame(&self, frame: Frame) -> Result<String, Invalid> {
        self.check()?;
        Ok(self.svg(frame.width(), frame.height()))
    }
}

impl Star {
    // Return a validation error only for a rule that the fields cannot say,
    // such as a rule between two fields.
    fn check(&self) -> Result<(), Invalid> {
        if self.wobble > 0. && self.points > 12 {
            return Err(Invalid::field(
                Self::FIELD.wobble,
                Message::new()
                    .en("A star with more than 12 points cannot wobble.")
                    .ja("頂点が12より多い星は、ゆらせません。"),
            ));
        }
        Ok(())
    }

    fn svg(&self, width: f64, height: f64) -> String {
        // Make every random number from the seed. The same arguments must
        // always give the same picture.
        let mut random = Random::new(self.seed.0);
        let corners = self.points * 2;
        let mut path = String::new();
        for corner in 0..corners {
            let reach = if corner % 2 == 0 { 1. } else { 1. - self.depth };
            let wobble = 1. - self.wobble * 0.4 * random.next();
            let angle = TAU * f64::from(corner) / f64::from(corners);
            let x = width * (0.5 + REACH * reach * wobble * angle.sin());
            let y = height * (0.5 - REACH * reach * wobble * angle.cos());
            let command = if corner == 0 { 'M' } else { 'L' };
            // Writing to a String never fails.
            let _ = write!(path, "{command}{x:.2} {y:.2}");
        }
        let stroke = match self.outline {
            Outline::None => String::new(),
            Outline::Thin => r##" stroke="#000000" stroke-width="1""##.to_owned(),
            Outline::Thick => r##" stroke="#000000" stroke-width="3""##.to_owned(),
        };
        let fill = self.fill.hex();

        // The root element needs `width`, `height` and `viewBox`.
        format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}"><path d="{path}Z" fill="#{fill}" stroke-linejoin="round"{stroke}/></svg>"##
        )
    }
}

/// Numbers from 0 to 1 that depend only on the seed.
struct Random(u32);

impl Random {
    fn new(seed: u32) -> Self {
        Self(seed)
    }

    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9);
        let mut mixed = self.0;
        mixed ^= mixed >> 16;
        mixed = mixed.wrapping_mul(0x85eb_ca6b);
        mixed ^= mixed >> 13;
        mixed = mixed.wrapping_mul(0xc2b2_ae35);
        mixed ^= mixed >> 16;
        f64::from(mixed) / f64::from(u32::MAX)
    }
}

// Call `export!` once, with the struct of your drawing function.
export!(Star);

#[cfg(test)]
mod tests {
    use super::*;

    fn star() -> Star {
        Star {
            points: 5,
            depth: 0.5,
            outline: Outline::None,
            fill: Color::parse("ffcc00").unwrap(),
            wobble: 0.,
            seed: Seed(1),
        }
    }

    #[test]
    fn a_star_has_two_corners_for_each_point() {
        let svg = star().draw().ok().unwrap();

        assert_eq!(svg.matches('L').count(), 9);
        assert!(svg.contains(r##"fill="#ffcc00""##));
    }

    #[test]
    fn the_same_arguments_give_the_same_picture() {
        let wobbly = || Star {
            wobble: 1.,
            seed: Seed(42),
            ..star()
        };

        assert_eq!(wobbly().draw().ok(), wobbly().draw().ok());
        assert_ne!(wobbly().draw().ok(), star().draw().ok());
    }

    #[test]
    fn a_star_with_many_points_cannot_wobble() {
        let star = Star {
            points: 13,
            wobble: 0.5,
            ..star()
        };

        assert!(star.draw().is_err());
    }

    #[test]
    fn a_star_in_a_frame_has_the_size_of_the_frame() {
        let frame = Frame::new(300.5, 40.).unwrap();

        let svg = star().draw_in_frame(frame).ok().unwrap();

        assert!(svg.contains(r#"width="300.5" height="40" viewBox="0 0 300.5 40""#));
    }

    #[test]
    fn the_outline_keeps_its_width_in_a_wide_frame() {
        let star = Star {
            outline: Outline::Thick,
            ..star()
        };
        let frame = Frame::new(2000., 100.).unwrap();

        let svg = star.draw_in_frame(frame).ok().unwrap();

        assert!(svg.contains(r#"stroke-width="3""#));
    }

    #[test]
    fn the_smallest_and_the_largest_frames_draw_a_star() {
        for (width, height) in [(1., 1.), (16384., 1.), (1., 16384.), (16384., 16384.)] {
            let frame = Frame::new(width, height).unwrap();

            assert!(star().draw_in_frame(frame).is_ok());
        }
    }

    #[test]
    fn the_same_frame_gives_the_same_picture() {
        let frame = Frame::new(300., 200.).unwrap();

        assert_eq!(
            star().draw_in_frame(frame).ok(),
            star().draw_in_frame(frame).ok()
        );
        assert_ne!(star().draw_in_frame(frame).ok(), star().draw().ok());
    }
}
