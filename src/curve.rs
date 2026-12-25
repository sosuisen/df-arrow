const DIGITS: u64 = 1000;
const LARGEST: f64 = 1e15;

#[derive(Debug, Clone, Copy)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

pub fn trace(path: &mut String, curve: impl Fn(f64) -> Point, stops: &[f64]) {
    for ends in stops.windows(2) {
        let (from, to) = (ends[0], ends[1]);
        let start = curve(from);
        let third = curve(from + (to - from) / 3.);
        let two_thirds = curve(from + (to - from) * 2. / 3.);
        let end = curve(to);
        let handle = |near: f64, second: f64, third: f64, far: f64| {
            (-5. * near + 18. * second - 9. * third + 2. * far) / 6.
        };
        let numbers = [
            handle(start.x, third.x, two_thirds.x, end.x),
            handle(start.y, third.y, two_thirds.y, end.y),
            handle(end.x, two_thirds.x, third.x, start.x),
            handle(end.y, two_thirds.y, third.y, start.y),
            end.x,
            end.y,
        ];
        path.push('C');
        for (index, number) in numbers.into_iter().enumerate() {
            if index > 0 {
                path.push(' ');
            }
            push_number(path, number);
        }
    }
}

pub fn step_to(path: &mut String, command: char, point: Point) {
    path.push(command);
    push_number(path, point.x);
    path.push(' ');
    push_number(path, point.y);
}

pub fn push_number(text: &mut String, value: f64) {
    let thousandths = (value.clamp(-LARGEST, LARGEST) * DIGITS as f64).round() as i64;
    if thousandths < 0 {
        text.push('-');
    }
    let thousandths = thousandths.unsigned_abs();
    let mut digits = [0_u8; 20];
    let mut count = 0;
    let mut whole = thousandths / DIGITS;
    loop {
        digits[count] = b'0' + (whole % 10) as u8;
        count += 1;
        whole /= 10;
        if whole == 0 {
            break;
        }
    }
    text.extend(digits[..count].iter().rev().map(|digit| char::from(*digit)));
    text.push('.');
    let fraction = thousandths % DIGITS;
    for place in [100, 10, 1] {
        text.push(char::from(b'0' + (fraction / place % 10) as u8));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: f64) -> String {
        let mut text = String::new();
        push_number(&mut text, value);
        text
    }

    // 数は、小数点以下3桁に丸めて書かれる。
    #[test]
    fn number_is_written_with_three_digits_after_the_point() {
        for (value, expected) in [
            (0., "0.000"),
            (2., "2.000"),
            (119.6, "119.600"),
            (0.0004, "0.000"),
            (0.0005, "0.001"),
            (9.9996, "10.000"),
            (16384.125, "16384.125"),
            (-3.25, "-3.250"),
            (-0.0126, "-0.013"),
            (12345678901.5, "12345678901.500"),
        ] {
            assert_eq!(text(value), expected);
        }
    }

    // 0に丸まる負の数に、符号は付かない。
    #[test]
    fn negative_number_that_rounds_to_zero_has_no_sign() {
        assert_eq!(text(-0.0004), "0.000");
        assert_eq!(text(-0.), "0.000");
    }

    // 大きすぎる数や、数でない値でも、有限の数として書かれる。
    #[test]
    fn huge_and_broken_values_are_written_as_finite_numbers() {
        assert_eq!(text(f64::INFINITY), "1000000000000000.000");
        assert_eq!(text(f64::NEG_INFINITY), "-1000000000000000.000");
        assert_eq!(text(f64::NAN), "0.000");
    }
}
