use std::io::{BufRead, Lines};
use std::str::FromStr;

#[derive(Debug, PartialEq)]
enum Button {
    Value(u32),
    Multiple(u32),
    Divide(u32),
    Switch(u32, u32),
    Oct,
    Bksp,
}

#[derive(Debug, PartialEq)]
struct ParseButtonError;

impl FromStr for Button {
    type Err = ParseButtonError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let bytes = s.as_bytes();

        match bytes {
            b"[oct]" => Ok(Button::Oct),
            b"[bksp]" => Ok(Button::Bksp),
            [b'[', value, b']'] => Ok(Button::Value((value - b'0') as u32)),
            [b'[', sign, value, b']'] => match sign {
                b'*' => Ok(Button::Multiple((value - b'0') as u32)),
                b'/' => Ok(Button::Divide((value - b'0') as u32)),
                _ => Err(ParseButtonError),
            },
            [b'[', a, b'-', b'>', b, b']'] => {
                Ok(Button::Switch((a - b'0') as u32, (b - b'0') as u32))
            }
            _ => Err(ParseButtonError),
        }
    }
}

#[test]
fn check_button_from_str() {
    assert_eq!(Button::from_str("[9]"), Ok(Button::Value(9)));
    assert_eq!(Button::from_str("[*9]"), Ok(Button::Multiple(9)));
    assert_eq!(Button::from_str("[/2]"), Ok(Button::Divide(2)));
    assert_eq!(Button::from_str("[1->9]"), Ok(Button::Switch(1, 9)));
    assert_eq!(Button::from_str("[oct]"), Ok(Button::Oct));
    assert_eq!(Button::from_str("[bksp]"), Ok(Button::Bksp));
}

fn to_octal(value: u32) -> u32 {
    let mut value = value;
    let mut ret = 0;
    let mut multiplier = 1;

    while value != 0 {
        let octal = value & 7;

        value >>= 3;

        ret += octal * multiplier;
        multiplier *= 10;
    }

    ret
}

#[test]
fn check_to_octal() {
    assert_eq!(to_octal(123), 173);
    assert_eq!(to_octal(173), 255);
}

fn switch(value: u32, a: u32, b: u32) -> u32 {
    let mut value = value;
    let mut ret = 0;
    let mut multiplier = 1;

    // shortcut and handle value = 0 and a = 0
    if value == a {
        return b;
    }

    while value != 0 {
        let digit = value % 10;
        let digit = if digit == a { b } else { digit };

        value /= 10;

        ret += digit * multiplier;
        multiplier *= 10;
    }

    ret
}

#[test]
fn check_switch() {
    assert_eq!(switch(101, 1, 8), 808);
    assert_eq!(switch(0, 0, 8), 8);
}

impl Button {
    fn next(&self, value: u32) -> u32 {
        match self {
            Button::Value(v) => value * 10 + v,
            Button::Multiple(v) => value * v,
            Button::Divide(v) => value / v,
            Button::Switch(a, b) => switch(value, *a, *b),
            Button::Oct => to_octal(value),
            Button::Bksp => value / 10,
        }
    }
}

const SIZE: usize = 10000;

fn do_compute(
    buttons: &[Button],
    values: &[u32],
    numbers: &mut [bool; SIZE],
    sum: &mut u32,
) -> Vec<u32> {
    let mut ret = vec![];

    for v in values {
        for b in buttons {
            let next = b.next(*v);

            if next < SIZE as u32 && !numbers[next as usize] {
                numbers[next as usize] = true;
                *sum += next;

                ret.push(next);
            }
        }
    }

    ret
}

fn resolve<T>(mut lines: Lines<T>) -> (u32, u32)
where
    T: BufRead,
{
    let line = lines.next().unwrap().unwrap();
    let buttons = line
        .split_whitespace()
        .map(|button| Button::from_str(button).unwrap())
        .collect::<Vec<_>>();

    let mut numbers = [false; SIZE];
    let mut values = vec![0];
    let mut sum = 0;

    for _ in 0..3 {
        values = do_compute(&buttons, &values, &mut numbers, &mut sum);
    }

    let p1 = sum;

    while !values.is_empty() {
        values = do_compute(&buttons, &values, &mut numbers, &mut sum);
    }

    (p1, sum)
}

#[test]
fn check() {
    const TEST: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()), (4268, 35332647));
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);
    (solution.0.to_string(), solution.1.to_string())
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
