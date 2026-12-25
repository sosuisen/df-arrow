use std::f64::consts::TAU;

use crate::curve::{Point, step_to, trace};
use crate::noise::Noise;
use crate::random::Random;
use crate::shape::{Arrow, CORNERS, Head, Size, dot, sum};

const LONGEST_STEP: f64 = TAU / 48.;
const WIDEST_BEND: f64 = TAU / 8.;
const DEEPEST_DENT: f64 = 0.2;
const TIE_MARGIN: f64 = 1e-6;
const SHORTEST_STRAIGHT: f64 = 1e-7;
const PIECES_PER_SIDE: usize = 3;
const PIECES: usize = PIECES_PER_SIDE * CORNERS;
const SAMPLES_PER_PIECE: usize = 40;
const SAMPLES_PER_SIDE: usize = SAMPLES_PER_PIECE * PIECES_PER_SIDE;
const SAMPLES: usize = SAMPLES_PER_PIECE * PIECES;

pub struct Outline {
    arrow: Arrow,
    pieces: Vec<Piece>,
    wobble: f64,
    noise: Noise,
}

pub struct Ruler {
    angles: Vec<f64>,
    distances: Vec<f64>,
}

struct Piece {
    start: f64,
    end: f64,
    part: Part,
}

#[derive(Clone, Copy)]
enum Part {
    Arc { corner: usize, from: f64 },
    Straight { edge: usize },
}

impl Outline {
    pub fn new(size: Size, head: Head, rounding: f64, wobble: f64, random: &mut Random) -> Self {
        let arrow = Arrow::new(size, head, rounding);
        let parts: Vec<(Part, f64)> = (0..CORNERS)
            .flat_map(|corner| {
                let next = (corner + 1) % CORNERS;
                let half_arc = |corner: usize| arrow.corners[corner].arc() / 2.;
                [
                    (Part::Arc { corner, from: 0.5 }, half_arc(corner)),
                    (Part::Straight { edge: corner }, arrow.straight(corner)),
                    (
                        Part::Arc {
                            corner: next,
                            from: 0.,
                        },
                        half_arc(next),
                    ),
                ]
            })
            .collect();
        let shortest = parts.iter().map(|(_, length)| length).sum::<f64>() * SHORTEST_STRAIGHT;
        let parts = parts.into_iter().map(|(part, length)| match part {
            Part::Straight { .. } => (part, length.max(shortest)),
            Part::Arc { .. } => (part, length),
        });
        let parts: Vec<(Part, f64)> = parts.collect();
        let total: f64 = parts.iter().map(|(_, length)| length).sum();
        let mut passed = 0.;
        let pieces = parts
            .into_iter()
            .map(|(part, length)| {
                let start = TAU * passed / total;
                passed += length;
                let end = TAU * passed / total;
                Piece { start, end, part }
            })
            .collect();
        Self {
            arrow,
            pieces,
            wobble,
            noise: Noise::new([2., 3., 4., 5., 6.], random),
        }
    }

    pub fn narrowest(&self) -> f64 {
        self.arrow.narrowest
    }

    pub fn path(&self, depth: f64) -> String {
        let mut path = String::new();
        step_to(&mut path, 'M', self.position(0., depth));
        trace(
            &mut path,
            |angle| self.position(angle, depth),
            &self.stops(0., TAU),
        );
        path.push('Z');
        path
    }

    pub fn position(&self, angle: f64, depth: f64) -> Point {
        let dent =
            self.arrow.narrowest / 2. * self.wobble * DEEPEST_DENT * (1. + self.noise.value(angle))
                / 2.;
        let (piece, along) = self.place(angle);
        self.point(piece.part, along, depth + dent)
    }

    pub fn foot(&self, angle: f64, depth: f64) -> f64 {
        let (piece, along) = self.place(angle);
        let Part::Straight { edge } = piece.part else {
            return angle;
        };
        let direction = self.arrow.corners[edge].leaving;
        let (start, end) = self.ends(edge, depth);
        let span = dot(sum(end, start, -1.), direction);
        if span <= TIE_MARGIN {
            return angle;
        }
        let above = self.point(piece.part, along, 0.);
        let below = (dot(sum(above, start, -1.), direction) / span).clamp(0., 1.);
        angle + (below - along) * (piece.end - piece.start)
    }

    pub fn stops(&self, from: f64, to: f64) -> Vec<f64> {
        let (low, high) = (from.min(to), from.max(to));
        let turns = (low / TAU).floor() as i32..=(high / TAU).floor() as i32;
        let mut breaks = vec![low];
        breaks.extend(
            turns
                .flat_map(|turn| {
                    self.pieces
                        .iter()
                        .map(move |piece| f64::from(turn) * TAU + piece.end)
                })
                .filter(|angle| *angle > low && *angle < high),
        );
        breaks.push(high);

        let mut stops = vec![low];
        for ends in breaks.windows(2) {
            let length = ends[1] - ends[0];
            let steps = self.steps(ends[0], length);
            stops.extend(
                (1..=steps).map(|step| ends[0] + length * f64::from(step) / f64::from(steps)),
            );
        }
        if from > to {
            stops.reverse();
        }
        stops
    }

    pub fn ruler(&self, depth: f64) -> Ruler {
        let angles: Vec<f64> = (0..=SAMPLES)
            .map(|sample| self.sample_angle(sample))
            .collect();
        let mut distances = vec![0.];
        let mut distance = 0.;
        let mut before = self.position(angles[0], depth);
        for angle in &angles[1..] {
            let after = self.position(*angle, depth);
            distance += (after.x - before.x).hypot(after.y - before.y);
            distances.push(distance);
            before = after;
        }
        Ruler { angles, distances }
    }

    fn steps(&self, start: f64, length: f64) -> i32 {
        let by_length = length / LONGEST_STEP;
        let (piece, _) = self.place(start + length / 2.);
        let by_bend = match piece.part {
            Part::Arc { corner, .. } if piece.end > piece.start => {
                let part = length / (piece.end - piece.start);
                self.arrow.corners[corner].turn / 2. * part / WIDEST_BEND
            }
            _ => 0.,
        };
        (by_length.max(by_bend) - 1e-9).ceil() as i32
    }

    fn point(&self, part: Part, along: f64, depth: f64) -> Point {
        match part {
            Part::Arc { corner, from } => self.arrow.on_arc(corner, from + along / 2., depth),
            Part::Straight { edge } => {
                let (start, end) = self.ends(edge, depth);
                sum(start, sum(end, start, -1.), along)
            }
        }
    }

    fn ends(&self, edge: usize, depth: f64) -> (Point, Point) {
        let next = (edge + 1) % CORNERS;
        (
            self.arrow.on_arc(edge, 1., depth),
            self.arrow.on_arc(next, 0., depth),
        )
    }

    fn place(&self, angle: f64) -> (&Piece, f64) {
        let angle = angle.rem_euclid(TAU);
        let index = self
            .pieces
            .partition_point(|piece| piece.end <= angle)
            .min(PIECES - 1);
        let piece = &self.pieces[index];
        let length = piece.end - piece.start;
        let along = if length > 0. {
            ((angle - piece.start) / length).clamp(0., 1.)
        } else {
            1.
        };
        (piece, along)
    }

    fn sample_angle(&self, sample: usize) -> f64 {
        match self.pieces.get(sample / SAMPLES_PER_PIECE) {
            Some(piece) => {
                let part = (sample % SAMPLES_PER_PIECE) as f64 / SAMPLES_PER_PIECE as f64;
                piece.start + (piece.end - piece.start) * part
            }
            None => TAU,
        }
    }
}

impl Ruler {
    pub fn marks(&self, wanted: f64, most: f64) -> Vec<f64> {
        let wanted = wanted.max(self.length() / most);
        (0..CORNERS)
            .flat_map(|side| {
                let (start, end) = (self.corner(side), self.corner(side + 1));
                let count = ((end - start) / wanted - TIE_MARGIN).round().max(1.);
                let period = (end - start) / count;
                (0..count as i32).map(move |index| start + period * f64::from(index))
            })
            .collect()
    }

    pub fn length(&self) -> f64 {
        self.distances[SAMPLES]
    }

    pub fn angle_at(&self, distance: f64) -> f64 {
        let turns = (distance / self.length()).floor();
        let rest = distance - turns * self.length();
        let next = self
            .distances
            .partition_point(|passed| *passed <= rest)
            .clamp(1, SAMPLES);
        let (before, after) = (self.distances[next - 1], self.distances[next]);
        let (from, to) = (self.angles[next - 1], self.angles[next]);
        let part = if after > before {
            (rest - before) / (after - before)
        } else {
            0.
        };
        TAU * turns + from + (to - from) * part
    }

    fn corner(&self, side: usize) -> f64 {
        self.distances[SAMPLES_PER_SIDE * side]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: Head = Head {
        width: 2.,
        height: 0.25,
    };
    const SHARP_LENGTH: f64 = 2. * 147. + 2. * 24. + 48.;

    fn outline(rounding: f64, wobble: f64, seed: u32) -> Outline {
        outline_in(200., 100., rounding, wobble, seed)
    }

    fn outline_in(width: f64, height: f64, rounding: f64, wobble: f64, seed: u32) -> Outline {
        let size = Size { width, height };
        Outline::new(size, HEAD, rounding, wobble, &mut Random::new(seed))
    }

    fn points(outline: &Outline, depth: f64) -> Vec<Point> {
        (0..1440)
            .map(|index| outline.position(TAU * f64::from(index) / 1440., depth))
            .collect()
    }

    fn slope() -> f64 {
        49_f64.hypot(48.)
    }

    fn depth_below_sharp_arrow(point: Point) -> f64 {
        let shaft = if point.x <= 149. {
            (point.x - 2.).min(24. - (point.y - 50.).abs())
        } else {
            f64::NEG_INFINITY
        };
        let slant = ((198. - point.x) * 48. - (point.y - 50.).abs() * 49.) / slope();
        let head = (point.x - 149.).min(slant);
        shaft.max(head)
    }

    const SHARP_CORNERS: [(f64, f64); CORNERS] = [
        (2., 26.),
        (149., 26.),
        (149., 2.),
        (198., 50.),
        (149., 98.),
        (149., 74.),
        (2., 74.),
    ];

    fn distances_to_sharp_edges(point: Point) -> Vec<(f64, f64)> {
        (0..CORNERS)
            .map(|edge| {
                let (from, to) = (SHARP_CORNERS[edge], SHARP_CORNERS[(edge + 1) % CORNERS]);
                let (along_x, along_y) = (to.0 - from.0, to.1 - from.1);
                let length = along_x.hypot(along_y);
                let (x, y) = (point.x - from.0, point.y - from.1);
                let to_line = (x * along_y - y * along_x).abs() / length;
                let along = ((x * along_x + y * along_y) / length).clamp(0., length);
                let to_edge = (x - along * along_x / length).hypot(y - along * along_y / length);
                (to_line, to_edge)
            })
            .collect()
    }

    // 角丸もゆらぎも0のとき、輪郭は、どの深さでも、辺から同じ幅だけ内側にある矢印である。へこんだ角では、とがったまま内側へ入る。
    #[test]
    fn outline_without_rounding_and_wobble_is_the_arrow_at_any_depth() {
        for depth in [0., 1., 5., 10.] {
            for point in points(&outline(0., 0., 1), depth) {
                let distances = distances_to_sharp_edges(point);
                let nearest = distances
                    .iter()
                    .map(|(_, to_edge)| *to_edge)
                    .fold(f64::INFINITY, f64::min);

                assert!(
                    distances
                        .iter()
                        .any(|(to_line, _)| (to_line - depth).abs() < 1e-9)
                );
                assert!((depth - 1e-9..=depth * 2_f64.sqrt() + 1e-9).contains(&nearest));
            }
        }
    }

    // 角度の0と1周は、軸の後ろの上の角である。
    #[test]
    fn outline_starts_and_ends_at_the_upper_back_corner() {
        let outline = outline(0., 0., 1);

        for angle in [0., TAU, -TAU, 3. * TAU] {
            let point = outline.position(angle, 0.);
            assert!((point.x - 2.).hypot(point.y - 26.) < 1e-6);
        }
    }

    // 角丸があるとき、輪郭は、とがった矢印の内側にあり、後ろの角は円弧である。
    #[test]
    fn rounding_keeps_the_outline_inside_and_makes_the_back_corners_arcs() {
        let outline = outline(0.5, 0., 1);
        let points = points(&outline, 0.);

        assert!(
            points
                .iter()
                .all(|point| depth_below_sharp_arrow(*point) > -1e-9)
        );
        let corners: Vec<_> = points
            .iter()
            .filter(|point| point.x < 14. && point.y < 38.)
            .collect();
        assert!(corners.len() > 5);
        assert!(
            corners
                .iter()
                .all(|point| ((point.x - 14.).hypot(point.y - 38.) - 12.).abs() < 1e-9)
        );
    }

    // ゆらぎが最大のとき、軸の上の辺と頭の付け根の段は、元の矢印の内側にあり、へこみは軸の太さの1割までである。
    #[test]
    fn full_wobble_dents_the_upper_shaft_and_the_step_by_at_most_a_tenth_of_the_shaft() {
        for seed in 0..100 {
            let outline = outline(0., 1., seed);
            let depths: Vec<f64> = (0..=600)
                .map(|index| TAU * (0.02 + 0.3 * f64::from(index) / 600.))
                .map(|angle| depth_below_sharp_arrow(outline.position(angle, 0.)))
                .collect();

            assert!(
                depths
                    .iter()
                    .all(|depth| (-1e-9..=4.8 + 1e-9).contains(depth))
            );
            assert!(depths.iter().any(|depth| *depth > 0.5));
        }
    }

    // 輪郭に沿って測った長さは、矢印の周の長さである。
    #[test]
    fn ruler_measures_the_arrow() {
        let length = outline(0., 0., 1).ruler(0.).length();

        assert!((length - (SHARP_LENGTH + 2. * slope())).abs() < 1e-9);
    }

    // 7つの角には、角丸とゆらぎによらず、必ず目盛りが付く。
    #[test]
    fn every_corner_has_a_mark() {
        for (rounding, wobble) in [(0., 0.), (0.5, 0.), (0., 1.), (1., 1.)] {
            let outline = outline(rounding, wobble, 42);
            let ruler = outline.ruler(0.);
            let angles: Vec<f64> = ruler
                .marks(7., 4000.)
                .iter()
                .map(|mark| ruler.angle_at(*mark))
                .collect();

            for side in 0..CORNERS {
                let corner = outline.pieces[side * PIECES_PER_SIDE].start;
                assert!(angles.iter().any(|angle| (angle - corner).abs() < 1e-9));
            }
        }
    }

    // 目盛りの間隔は、どの辺でも、頼んだ間隔に近い。
    #[test]
    fn marks_have_about_the_wanted_gap_on_every_side() {
        let ruler = outline_in(800., 400., 0., 0., 1).ruler(0.);
        let mut marks = ruler.marks(4., 4000.);
        marks.push(ruler.length());

        assert!(
            marks
                .windows(2)
                .all(|pair| (pair[1] - pair[0] - 4.).abs() < 0.1)
        );
    }

    // 大きな枠でも、目盛りの数は上限を大きく超えない。
    #[test]
    fn marks_of_the_largest_frame_stay_under_the_limit() {
        for (width, height) in [(16384., 16384.), (16384., 1.), (1., 16384.)] {
            let marks = outline_in(width, height, 0., 0., 1)
                .ruler(0.)
                .marks(0.01, 4000.);

            assert!((3900..=4010).contains(&marks.len()));
        }
    }

    // 辺の上の点の足は、深さのある辺へ垂直に下ろした点である。
    #[test]
    fn foot_is_straight_below_a_point_on_an_edge() {
        let outline = outline(0., 0., 1);
        let on_shaft =
            outline.pieces[1].start + 0.3 * (outline.pieces[1].end - outline.pieces[1].start);
        let above = outline.position(on_shaft, 0.);
        let below = outline.position(outline.foot(on_shaft, 5.), 5.);

        assert!((below.x - above.x).abs() < 1e-9);
        assert!((below.y - above.y - 5.).abs() < 1e-9);
    }

    // 角の近くの点の足は、深さのある辺の端で止まる。
    #[test]
    fn foot_stops_at_the_end_of_the_deeper_edge() {
        let outline = outline(0., 0., 1);
        let near_back = outline.pieces[1].start + 1e-3;
        let below = outline.position(outline.foot(near_back, 5.), 5.);

        assert!((below.x - 7.).abs() < 1e-9 && (below.y - 31.).abs() < 1e-9);
    }

    // 円弧は、8分の1回転より大きく曲がらない区間に分かれる。
    #[test]
    fn arcs_are_cut_into_steps_of_at_most_an_eighth_of_a_turn() {
        let outline = outline_in(400., 100., 1., 0., 1);
        let stops = outline.stops(0., TAU);
        let direction = |angle: f64, step: f64| {
            let (from, to) = (
                outline.position(angle - step, 0.),
                outline.position(angle + step, 0.),
            );
            (to.y - from.y).atan2(to.x - from.x)
        };
        let mut arcs = 0;

        for ends in stops.windows(2) {
            let length = ends[1] - ends[0];
            let (piece, _) = outline.place(ends[0] + length / 2.);
            if matches!(piece.part, Part::Arc { .. }) {
                let step = length * 1e-3;
                let bend = (direction(ends[1] - 2. * step, step)
                    - direction(ends[0] + 2. * step, step))
                .rem_euclid(TAU);
                assert!(bend < WIDEST_BEND + 1e-3);
                arcs += 1;
            }
        }
        assert!(arcs >= 10);
    }

    // 角丸が1でも、頭の幅が1でも、深さのある輪郭は途切れない。へこんだ角の隣の辺が、長さ0でも残る。
    #[test]
    fn deeper_outline_has_no_gap_beside_an_inner_corner() {
        for (head_width, rounding) in [(2., 1.), (1., 0.), (1., 1.)] {
            let head = Head {
                width: head_width,
                height: 0.25,
            };
            let size = Size {
                width: 200.,
                height: 100.,
            };
            let outline = Outline::new(size, head, rounding, 0., &mut Random::new(1));

            for ends in outline.stops(0., TAU).windows(2) {
                let before = outline.position(ends[1] - 1e-12, 5.);
                let after = outline.position(ends[1], 5.);
                assert!((after.x - before.x).hypot(after.y - before.y) < 1e-3);
            }
        }
    }

    // 逆向きの区間は、同じ点を逆の順にたどる。
    #[test]
    fn stops_of_a_backward_range_are_the_forward_ones_reversed() {
        let outline = outline(0.3, 0., 1);
        let mut backward = outline.stops(TAU + 0.4, -0.2);
        backward.reverse();

        assert_eq!(outline.stops(-0.2, TAU + 0.4), backward);
        assert_eq!(backward[0], -0.2);
        assert_eq!(*backward.last().unwrap(), TAU + 0.4);
    }
}
