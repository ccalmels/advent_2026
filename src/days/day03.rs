use std::io::{BufRead, Lines};
use rayon::prelude::*;

const SIZE: usize = if cfg!(test) { 5 } else { 141 };

fn resolve<T>(lines: Lines<T>) -> (u32, u32)
where
    T: BufRead,
{
    let mut grid = [[0; SIZE]; SIZE];
    let mut points = vec![];

    for (y, line) in lines.enumerate() {
        let line = line.unwrap();

        for (x, &tree) in line.as_bytes().iter().enumerate() {
            if tree == b'#' {
                grid[y][x] = 1;

                points.push((x, y));
            }
        }
    }

    (0..points.len()-1).into_par_iter().fold(|| (0, 0),
        |(p1, p2), a| {
            let (x_a, y_a) = points[a];

            points.iter().skip(a+1).fold((p1, p2), |(p1, p2), &(x_c, y_c)|{
                if x_c <= x_a || y_c < y_a {
                    return (p1, p2);
                }
                let (delta_x, delta_y) = (x_c - x_a, y_c - y_a);

                // look for B
                if x_a + x_c + delta_y >= 2 * SIZE {
                    return (p1, p2);
                }
                if y_a + y_c < delta_x || y_a + y_c + delta_y >= 2 * SIZE {
                    return (p1, p2);
                }
                let x_b = x_a + x_c + delta_y;
                let y_b = y_a + y_c - delta_x;

                if x_b % 2 != 0 || y_b % 2 != 0 {
                    return (p1, p2);
                }

                let x_b = x_b / 2;
                let y_b = y_b / 2;

                if grid[y_b][x_b] == 0 {
                    return (p1, p2);
                }

                // look for D
                if x_a + x_c < delta_y || x_a + x_c - delta_y >= 2 * SIZE {
                    return (p1, p2);
                }
                if y_a + y_c + delta_x >= 2 * SIZE {
                    return (p1, p2);
                }
                let x_d = (x_a + x_c - delta_y) / 2;
                let y_d = (y_a + y_c + delta_x) / 2;

                if grid[y_d][x_d] == 0 {
                    return (p1, p2);
                }

                (p1 + (delta_x == delta_y) as u32, p2 + 1)
            })
        }).reduce(||(0, 0), |(a1, a2), (b1, b2)| (a1 + b1, a2 + b2))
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
