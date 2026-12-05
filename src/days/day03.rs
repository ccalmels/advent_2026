use rayon::prelude::*;
use std::io::{BufRead, Lines};

const SIZE: usize = if cfg!(test) { 5 } else { 141 };
const S: i32 = SIZE as i32;

struct Point {
    x: i32,
    y: i32,
}

fn count_square(points: Vec<Point>, grid: &[[bool; SIZE]; SIZE]) -> (u32, u32) {
    if points.len() < 2 {
        return (0, 0);
    }

    (0..points.len() - 1)
        .into_par_iter()
        .fold(
            || (0, 0),
            |acc, i| {
                let a = &points[i];

                ((i + 1)..points.len()).fold(acc, |(p1, p2), j| {
                    let c = &points[j];

                    if c.x <= a.x {
                        // by construction c.y >= a.y
                        return (p1, p2);
                    }

                    let (dx, dy) = (c.x - a.x, c.y - a.y);

                    let b = Point {
                        x: a.x + (dx + dy) / 2,
                        y: a.y + (dy - dx) / 2,
                    };
                    if b.x >= S || b.y < 0 || b.y >= S || !grid[b.y as usize][b.x as usize] {
                        return (p1, p2);
                    }

                    let d = Point {
                        x: a.x + (dx - dy) / 2,
                        y: a.y + (dy + dx) / 2,
                    };
                    if d.x >= S || d.x < 0 || d.y >= S || !grid[d.y as usize][d.x as usize] {
                        return (p1, p2);
                    }

                    (p1 + (dx == dy) as u32, p2 + 1)
                })
            },
        )
        .reduce(|| (0, 0), |(a1, a2), (b1, b2)| (a1 + b1, a2 + b2))
}

fn resolve<T>(lines: Lines<T>) -> (u32, u32)
where
    T: BufRead,
{
    let mut grid = [[false; SIZE]; SIZE];
    let mut even_points = vec![];
    let mut odd_points = vec![];

    for (y, line) in lines.enumerate() {
        let line = line.unwrap();

        for (x, &tree) in line.as_bytes().iter().enumerate() {
            if tree == b'#' {
                grid[y][x] = true;

                if (x + y) % 2 == 0 {
                    even_points.push(Point {
                        x: x as i32,
                        y: y as i32,
                    })
                } else {
                    odd_points.push(Point {
                        x: x as i32,
                        y: y as i32,
                    });
                }
            }
        }
    }

    let (even, odd) = rayon::join(
        || count_square(even_points, &grid),
        || count_square(odd_points, &grid),
    );

    (even.0 + odd.0, even.1 + odd.1)
}

#[test]
fn check() {
    const TEST: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()), (5, 6));

    const TEST2: &str = "#####
#####
#####
#####
#####";

    assert_eq!(resolve(Cursor::new(TEST2).lines()).0, 30);

    const TEST3: &str = ".##..
.##.#
.....
#.##.
..##.";

    assert_eq!(resolve(Cursor::new(TEST3).lines()).0, 2);

    const TEST4: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    assert_eq!(resolve(Cursor::new(TEST4).lines()).1, 5);
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);
    (solution.0.to_string(), solution.1.to_string())
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
