use std::io::{BufRead, Lines};
use std::str::FromStr;

#[derive(Debug)]
enum Instruction {
    Add(i64),
    AddGreater(i64, i64),
    AddLess(i64, i64),
    Sub(i64),
    SubGreater(i64, i64),
    SubLess(i64, i64),
}

#[derive(Debug, PartialEq)]
struct ParseInstructionError;

impl FromStr for Instruction {
    type Err = ParseInstructionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let split = s.split_whitespace().collect::<Vec<_>>();
        let is_add = split[2] == "acc";

        if split.len() < 6 {
            if is_add {
                Ok(Instruction::Add(split[4].parse::<i64>().unwrap()))
            } else {
                Ok(Instruction::Sub(split[2].parse::<i64>().unwrap()))
            }
        } else {
            let is_greater = split[7] == ">";

            match (is_add, is_greater) {
                (true, true) => Ok(Instruction::AddGreater(
                    split[4].parse::<i64>().unwrap(),
                    split[8].parse::<i64>().unwrap(),
                )),
                (true, false) => Ok(Instruction::AddLess(
                    split[4].parse::<i64>().unwrap(),
                    split[8].parse::<i64>().unwrap(),
                )),
                (false, true) => Ok(Instruction::SubGreater(
                    split[2].parse::<i64>().unwrap(),
                    split[8].parse::<i64>().unwrap(),
                )),
                (false, false) => Ok(Instruction::SubLess(
                    split[2].parse::<i64>().unwrap(),
                    split[8].parse::<i64>().unwrap(),
                )),
            }
        }
    }
}

impl Instruction {
    fn next(&self, acc: i64) -> i64 {
        match self {
            Self::Add(v) => acc + v,
            Self::AddGreater(v, c) => {
                if acc > *c {
                    acc + v
                } else {
                    acc
                }
            }
            Self::AddLess(v, c) => {
                if acc < *c {
                    acc + v
                } else {
                    acc
                }
            }
            Self::Sub(v) => v - acc,
            Self::SubGreater(v, c) => {
                if acc > *c {
                    v - acc
                } else {
                    acc
                }
            }
            Self::SubLess(v, c) => {
                if acc < *c {
                    v - acc
                } else {
                    acc
                }
            }
        }
    }

    fn reverse(&self, ranges: &mut Vec<(i64, i64)>, (min, max): (i64, i64)) {
        match self {
            Self::Add(v) => ranges.push((min - v, max - v)),
            Self::AddGreater(v, c) => {
                if max - v > *c {
                    ranges.push(((min - v).max(*c + 1), max - v));
                }

                if min <= *c {
                    ranges.push((min, max.min(*c)));
                }
            }
            Self::AddLess(v, c) => {
                if min - v < *c {
                    ranges.push((min - v, (max - v).min(*c - 1)));
                }

                if max >= *c {
                    ranges.push((min.max(*c), max));
                }
            }
            Self::Sub(v) => ranges.push((v - max, v - min)),
            Self::SubGreater(v, c) => {
                if v - min > *c {
                    ranges.push(((v - max).max(*c + 1), v - min));
                }

                if max <= *c {
                    ranges.push((min, max.min(*c)));
                }
            }
            Self::SubLess(v, c) => {
                if v - max < *c {
                    ranges.push((v - max, (v - min).min(*c - 1)));
                }

                if max >= *c {
                    ranges.push((min.max(*c), max));
                }
            }
        }
    }
}

#[test]
fn check_instruction() {
    assert_eq!(Instruction::AddLess(48, 460).next(2026), 2026);
    assert_eq!(Instruction::AddLess(48, 460).next(300), 348);

    let mut ranges = vec![];
    Instruction::Add(48).reverse(&mut ranges, (2, 3));

    assert_eq!(ranges, vec![(-46, -45)]);

    ranges.clear();
    Instruction::Sub(48).reverse(&mut ranges, (48, 50));

    assert_eq!(ranges, vec![(-2, 0)]);
}

fn merge_overlapping(mut ranges: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    ranges.sort_unstable_by_key(|v| v.0);

    let mut ret = vec![ranges[0]];

    for r in &ranges[1..] {
        let last = ret.last_mut().unwrap();

        if r.0 <= last.1 + 1 {
            last.1 = last.1.max(r.1);
        } else {
            ret.push(*r);
        }
    }

    ret
}

fn resolve<T>(lines: Lines<T>) -> (i64, i64)
where
    T: BufRead,
{
    let instructions = lines
        .map(|l| Instruction::from_str(&l.unwrap()).unwrap())
        .collect::<Vec<_>>();

    let p1 = instructions
        .iter()
        .fold(2026, |acc, instruction| instruction.next(acc));

    let accs = instructions
        .iter()
        .rev()
        .fold(vec![(2026, 2026)], |accs, instruction| {
            let mut tmp = vec![];

            for range in accs {
                instruction.reverse(&mut tmp, range);
            }

            merge_overlapping(tmp)
        });

    let p2 = accs.into_iter().map(|(a, b)| b - a + 1).sum::<i64>();

    (p1, p2)
}

#[test]
fn check() {
    const TEST: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()), (3545, 40));
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);
    (solution.0.to_string(), solution.1.to_string())
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
