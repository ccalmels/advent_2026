use std::io::{BufRead, Lines};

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

    let (mut p1, mut p2) = (0, 0);

    for a in 0..points.len()-1 {
        let (x_a, y_a) = points[a];

        for &(x_c, y_c) in points.iter().skip(a+1) {
            if x_c <= x_a || y_c < y_a {
                continue;
            }
            let (delta_x, delta_y) = (x_c - x_a, y_c - y_a);

            // look for B
            if x_a + x_c + delta_y >= 2 * SIZE {
                continue;
            }
            if y_a + y_c < delta_x || x_a + x_c + delta_y >= 2 * SIZE {
                continue;
            }
            let x_b = x_a + x_c + delta_y;
            let y_b = y_a + y_c - delta_x;

            if x_b % 2 != 0 || y_b % 2 != 0 {
                continue;
            }

            let x_b = x_b / 2;
            let y_b = y_b / 2;

            if grid[y_b][x_b] == 0 {
                continue;
            }

            // look for D
            if x_a + x_c < delta_y || x_a + x_c - delta_y >= 2 * SIZE {
                continue;
            }
            if y_a + y_c + delta_x >= 2 * SIZE {
                continue;
            }
            let x_d = (x_a + x_c - delta_y) / 2;
            let y_d = (y_a + y_c + delta_x) / 2;

            if grid[y_d][x_d] == 0 {
                continue;
            }

            if delta_x == delta_y {
                p1 += 1;
            }
            p2 += 1;
        }
    }

    (p1, p2)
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
