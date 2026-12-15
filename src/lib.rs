//! A sample drawing function: a star.
//!
//! Change this file into your own drawing function. Write all your code in `src/`.
//! The rules are in docs/rules.md.

use std::f64::consts::TAU;
use std::fmt::Write;

use drawing_function_sdk::{Arguments, Choice, Color, Draw, Invalid, Seed, export};

// The fields of this struct are the fields that the app shows, in this order.
// `name` and `description` are what a user of the app reads.
// Raise `plugin_version` when you change the fields or the picture of a
// plugin that people already use.
#[derive(Arguments)]
#[drawing_function(
    name = "Star",
    description = "Draws a star. Choose the number of its points.",
    plugin_version = 1
)]
pub struct Star {
    #[field(label = "Points", min = 3, max = 20, default = 5)]
    points: i32,
    #[field(label = "Depth", min = 0.1, max = 0.9, default = 0.5)]
    depth: f64,
    #[field(label = "Outline", default = Outline::None)]
    outline: Outline,
    #[field(label = "Color", default = "ffcc00ff")]
    fill: Color,
    #[field(label = "Wobble", min = 0.0, max = 1.0, default = 0.0)]
    wobble: f64,
    #[field(label = "Seed", default = 1)]
    seed: Seed,
}

#[derive(Clone, Copy, PartialEq, Eq, Choice)]
enum Outline {
    #[label("None")]
    None,
    #[label("Thin")]
    Thin,
    #[label("Thick")]
    Thick,
}

const SIZE: f64 = 100.;
const CENTER: f64 = SIZE / 2.;
const RADIUS: f64 = 46.;

impl Draw for Star {
    fn draw(&self) -> Result<String, Invalid> {
        // Return a validation error only for a rule that the fields cannot say,
        // such as a rule between two fields.
        if self.wobble > 0. && self.points > 12 {
            return Err(Invalid::field(
                Self::FIELD.wobble,
                "A star with more than 12 points cannot wobble.",
            ));
        }

        // Make every random number from the seed. The same arguments must
        // always give the same picture.
        let mut random = Random::new(self.seed.0);
        let corners = self.points * 2;
        let mut path = String::new();
        for corner in 0..corners {
            let reach = if corner % 2 == 0 { 1. } else { 1. - self.depth };
            let wobble = 1. - self.wobble * 0.4 * random.next();
            let angle = TAU * f64::from(corner) / f64::from(corners);
            let x = CENTER + RADIUS * reach * wobble * angle.sin();
            let y = CENTER - RADIUS * reach * wobble * angle.cos();
            let command = if corner == 0 { 'M' } else { 'L' };
            // Writing to a String never fails.
            let _ = write!(path, "{command}{x:.2} {y:.2}");
        }
        let stroke = match self.outline {
            Outline::None => String::new(),
            Outline::Thin => r##" stroke="#000000" stroke-width="1""##.to_owned(),
            Outline::Thick => r##" stroke="#000000" stroke-width="3""##.to_owned(),
        };
        let Color {
            red,
            green,
            blue,
            opacity,
        } = self.fill;

        // The root element needs `width`, `height` and `viewBox`.
        Ok(format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SIZE}" height="{SIZE}" viewBox="0 0 {SIZE} {SIZE}"><path d="{path}Z" fill="#{red:02x}{green:02x}{blue:02x}" fill-opacity="{:.3}" stroke-linejoin="round"{stroke}/></svg>"##,
            f64::from(opacity) / 255.
        ))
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
            fill: Color::parse("ffcc00ff").unwrap(),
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
}
