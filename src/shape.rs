use crate::curve::Point;

pub const CORNERS: usize = 7;

const WIDEST_MARGIN: f64 = 2.;
const MARGIN_PART: f64 = 0.02;
const SMALLEST_SPREAD: f64 = 1e-12;
const STEPS: [usize; 2] = [1, 4];

#[derive(Clone, Copy)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy)]
pub struct Head {
    pub width: f64,
    pub height: f64,
}

pub struct Arrow {
    pub corners: [Corner; CORNERS],
    pub edges: [f64; CORNERS],
    pub narrowest: f64,
}

pub struct Corner {
    vertex: Point,
    mitre: Point,
    radius: f64,
    start: f64,
    pub turn: f64,
    half_turn_tangent: f64,
    pub leaving: Point,
}

impl Arrow {
    pub fn new(size: Size, head: Head, rounding: f64) -> Self {
        let margin = (size.width.min(size.height) * MARGIN_PART).min(WIDEST_MARGIN);
        let (length, thickness) = (size.width - 2. * margin, size.height - 2. * margin);
        let head_length = length * head.height;
        let shaft = thickness / head.width;
        let step = (thickness - shaft) / 2.;
        let slope = head_length.hypot(thickness / 2.);

        let (left, right, middle) = (margin, size.width - margin, size.height / 2.);
        let neck = right - head_length;
        let (top, bottom) = (middle - shaft / 2., middle + shaft / 2.);
        let vertices = [
            (left, top),
            (neck, top),
            (neck, margin),
            (right, middle),
            (neck, size.height - margin),
            (neck, bottom),
            (left, bottom),
        ]
        .map(|(x, y)| Point { x, y });
        let (along, across) = (head_length / slope, thickness / 2. / slope);
        let directions = [
            (1., 0.),
            (0., -1.),
            (along, across),
            (-along, across),
            (0., -1.),
            (-1., 0.),
            (0., -1.),
        ]
        .map(|(x, y)| Point { x, y });
        let edges = [
            length - head_length,
            step,
            slope,
            slope,
            step,
            length - head_length,
            shaft,
        ];

        let before = |corner: usize| (corner + CORNERS - 1) % CORNERS;
        let is_convex = |corner: usize| cross(directions[before(corner)], directions[corner]) > 0.;
        let room = |edge: usize, far: usize| edges[edge] * if is_convex(far) { 0.5 } else { 1. };
        let corners = std::array::from_fn(|corner| {
            let (arriving, leaving) = (directions[before(corner)], directions[corner]);
            let half_turn_tangent =
                length_of(sum(leaving, arriving, -1.)) / length_of(sum(leaving, arriving, 1.));
            let radius = if is_convex(corner) {
                let room =
                    room(before(corner), before(corner)).min(room(corner, (corner + 1) % CORNERS));
                rounding * room / half_turn_tangent
            } else {
                0.
            };
            let (inward_before, inward_after) = (inward(arriving), inward(leaving));
            let spread = (1. + dot(inward_before, inward_after)).max(SMALLEST_SPREAD);
            let both = sum(inward_before, inward_after, 1.);
            Corner {
                vertex: vertices[corner],
                mitre: Point {
                    x: both.x / spread,
                    y: both.y / spread,
                },
                radius,
                start: (-inward_before.y).atan2(-inward_before.x),
                turn: 2. * half_turn_tangent.atan(),
                half_turn_tangent,
                leaving,
            }
        });
        Self {
            corners,
            edges,
            narrowest: shaft.min(head_length).min(length - head_length),
        }
    }

    pub fn on_arc(&self, corner: usize, part: f64, depth: f64) -> Point {
        let step = STEPS
            .into_iter()
            .find(|step| corner == *step || corner == step + 1);
        match step {
            Some(step) if self.is_flipped(step, depth) => self.meeting(step, depth),
            _ => self.corners[corner].on_arc(part, depth),
        }
    }

    fn is_flipped(&self, edge: usize, depth: f64) -> bool {
        let start = self.corners[edge].on_arc(1., depth);
        let end = self.corners[edge + 1].on_arc(0., depth);
        dot(sum(end, start, -1.), self.corners[edge].leaving) < 0.
    }

    fn meeting(&self, edge: usize, depth: f64) -> Point {
        let (before, after) = (&self.corners[edge - 1], &self.corners[edge + 1]);
        let start = sum(before.vertex, inward(before.leaving), depth);
        let end = sum(after.vertex, inward(after.leaving), depth);
        let along =
            cross(sum(end, start, -1.), after.leaving) / cross(before.leaving, after.leaving);
        sum(start, before.leaving, along)
    }

    pub fn straight(&self, edge: usize) -> f64 {
        let next = &self.corners[(edge + 1) % CORNERS];
        (self.edges[edge] - self.corners[edge].tangent() - next.tangent()).max(0.)
    }
}

impl Corner {
    fn on_arc(&self, part: f64, depth: f64) -> Point {
        let radius = (self.radius - depth).max(0.);
        let center = sum(self.vertex, self.mitre, depth + radius);
        if radius <= 0. {
            return center;
        }
        let angle = self.start + self.turn * part;
        Point {
            x: center.x + radius * angle.cos(),
            y: center.y + radius * angle.sin(),
        }
    }

    pub fn arc(&self) -> f64 {
        self.radius * self.turn
    }

    fn tangent(&self) -> f64 {
        self.radius * self.half_turn_tangent
    }
}

pub fn sum(first: Point, second: Point, scale: f64) -> Point {
    Point {
        x: first.x + second.x * scale,
        y: first.y + second.y * scale,
    }
}

pub fn dot(first: Point, second: Point) -> f64 {
    first.x * second.x + first.y * second.y
}

fn cross(first: Point, second: Point) -> f64 {
    first.x * second.y - first.y * second.x
}

fn inward(direction: Point) -> Point {
    Point {
        x: -direction.y,
        y: direction.x,
    }
}

fn length_of(vector: Point) -> f64 {
    vector.x.hypot(vector.y)
}

#[cfg(test)]
mod tests {
    use std::f64::consts::TAU;

    use super::*;

    fn arrow(width: f64, height: f64, head: (f64, f64), rounding: f64) -> Arrow {
        let head = Head {
            width: head.0,
            height: head.1,
        };
        Arrow::new(Size { width, height }, head, rounding)
    }

    fn sharp_points(arrow: &Arrow, depth: f64) -> Vec<(f64, f64)> {
        arrow
            .corners
            .iter()
            .map(|corner| corner.on_arc(0.5, depth))
            .map(|point| (point.x, point.y))
            .collect()
    }

    fn assert_points(actual: &[(f64, f64)], expected: &[(f64, f64)]) {
        assert_eq!(actual.len(), expected.len());
        for (actual, expected) in actual.iter().zip(expected) {
            assert!(
                (actual.0 - expected.0).hypot(actual.1 - expected.1) < 1e-9,
                "{actual:?} is not {expected:?}"
            );
        }
    }

    // 角丸が0のとき、7つの角は、枠から余白だけ内側の、右向きの矢印の頂点である。
    #[test]
    fn sharp_arrow_has_its_seven_corners_inside_the_margin() {
        let arrow = arrow(200., 100., (2., 0.25), 0.);

        assert_points(
            &sharp_points(&arrow, 0.),
            &[
                (2., 26.),
                (149., 26.),
                (149., 2.),
                (198., 50.),
                (149., 98.),
                (149., 74.),
                (2., 74.),
            ],
        );
    }

    // 頭の幅は軸の太さを決め、頭の高さは頭の長さを決める。
    #[test]
    fn head_width_sets_the_shaft_and_head_height_sets_the_head_length() {
        let arrow = arrow(200., 100., (4., 0.5), 0.);
        let points = sharp_points(&arrow, 0.);

        assert_points(&points[..2], &[(2., 38.), (100., 38.)]);
        assert_points(&points[5..], &[(100., 62.), (2., 62.)]);
    }

    // 深さがあると、どの辺も、同じ幅だけ内側に入る。
    #[test]
    fn depth_moves_every_edge_inward_by_the_same_distance() {
        let arrow = arrow(200., 100., (2., 0.25), 0.);
        let points = sharp_points(&arrow, 5.);
        let slope = 49_f64.hypot(48.);

        assert_points(&points[..2], &[(7., 31.), (154., 31.)]);
        assert_points(&points[5..], &[(154., 69.), (7., 69.)]);
        assert!((points[2].0 - 154.).abs() < 1e-9);
        assert!((points[3].1 - 50.).abs() < 1e-9);
        assert!((points[3].0 - (198. - 5. * slope / 48.)).abs() < 1e-9);
    }

    // 角丸が1のとき、出っ張った角は、辺に収まる最大の円弧になり、へこんだ角はとがったままである。
    #[test]
    fn full_rounding_gives_the_largest_arcs_and_keeps_the_inner_corners_sharp() {
        let arrow = arrow(200., 100., (2., 0.25), 1.);
        let radii: Vec<f64> = arrow.corners.iter().map(|corner| corner.radius).collect();

        assert!((radii[0] - 24.).abs() < 1e-9);
        assert!((radii[6] - 24.).abs() < 1e-9);
        assert_eq!((radii[1], radii[5]), (0., 0.));
        assert!(radii[2] > 0. && radii[3] > 0. && radii[4] > 0.);
        assert!(arrow.straight(6).abs() < 1e-9);
        assert!(arrow.straight(1).abs() < 1e-9);
        assert!(arrow.straight(2) > 0.);
    }

    // 円弧の両端は、角をはさむ2つの辺の上にある。
    #[test]
    fn arcs_touch_both_edges_of_their_corner() {
        let arrow = arrow(200., 100., (2., 0.25), 0.5);
        let back_top = &arrow.corners[0];
        let (from, to) = (back_top.on_arc(0., 0.), back_top.on_arc(1., 0.));

        assert!((from.x - 2.).abs() < 1e-9 && (from.y - 38.).abs() < 1e-9);
        assert!((to.x - 14.).abs() < 1e-9 && (to.y - 26.).abs() < 1e-9);
        let tip = &arrow.corners[3];
        let (from, to) = (tip.on_arc(0., 0.), tip.on_arc(1., 0.));
        assert!((from.y + to.y - 100.).abs() < 1e-9);
        assert!((from.x - to.x).abs() < 1e-9);
        assert!(tip.on_arc(0.5, 0.).x < 198.);
    }

    // 深さが半径を超えると、円弧は1点になり、角がとがる。
    #[test]
    fn arc_becomes_a_sharp_corner_below_its_radius() {
        let arrow = arrow(200., 100., (2., 0.25), 0.5);
        let back_top = &arrow.corners[0];

        for part in [0., 0.5, 1.] {
            let point = back_top.on_arc(part, 15.);
            assert!((point.x - 17.).abs() < 1e-9 && (point.y - 41.).abs() < 1e-9);
        }
    }

    // 出っ張った角の向きの変化は、合わせて1回転半である。
    #[test]
    fn turns_of_the_convex_corners_add_up_to_one_turn_and_a_half() {
        let arrow = arrow(300., 80., (3., 0.3), 0.3);
        let convex: f64 = [0, 2, 3, 4, 6]
            .iter()
            .map(|corner| arrow.corners[*corner].turn)
            .sum();

        assert!((convex - TAU * 1.5).abs() < 1e-9);
    }

    // 頭の付け根の段が深さより短いとき、段は消え、軸の辺と頭の斜めの辺が1点で出会う。
    #[test]
    fn step_shorter_than_the_depth_becomes_one_point() {
        for (head_width, top) in [(1., 2.), (1.1, 50. - 48. / 1.1)] {
            let arrow = arrow(200., 100., (head_width, 0.25), 0.);
            let slope = 49_f64.hypot(48.);

            for (inner, outer, side) in [(1, 2, 1.), (5, 4, -1.)] {
                let point = arrow.on_arc(inner, 0.5, 5.);
                let same = arrow.on_arc(outer, 0.5, 5.);
                let to_slant = ((198. - point.x) * 48. - (point.y - 50.).abs() * 49.) / slope;

                assert!((point.x - same.x).hypot(point.y - same.y) < 1e-9);
                assert!((point.y - 50. + side * (50. - top - 5.)).abs() < 1e-9);
                assert!((to_slant - 5.).abs() < 1e-9);
            }
        }
    }

    // 段が深さより長いとき、段は残る。
    #[test]
    fn step_longer_than_the_depth_stays() {
        let arrow = arrow(200., 100., (2., 0.25), 0.);
        let (inner, outer) = (arrow.on_arc(1, 0.5, 5.), arrow.on_arc(2, 0.5, 5.));

        assert!((inner.x - 154.).abs() < 1e-9 && (inner.y - 31.).abs() < 1e-9);
        assert!((outer.x - 154.).abs() < 1e-9 && outer.y < 20.);
    }

    // 頭の幅が1でも、どんな枠でも、角の位置は有限である。
    #[test]
    fn corners_are_finite_in_every_frame_and_with_every_head() {
        for (width, height) in [(1., 1.), (16384., 1.), (1., 16384.), (16384., 16384.)] {
            for head in [(1., 0.05), (1., 0.95), (10., 0.05), (10., 0.95)] {
                for rounding in [0., 1.] {
                    let arrow = arrow(width, height, head, rounding);
                    for corner in &arrow.corners {
                        for depth in [0., 0.4, 1000.] {
                            let point = corner.on_arc(0.3, depth);
                            assert!(point.x.is_finite() && point.y.is_finite());
                        }
                    }
                    assert!(arrow.narrowest > 0.);
                }
            }
        }
    }
}
