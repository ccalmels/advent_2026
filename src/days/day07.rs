use std::collections::HashMap;
use std::io::{BufRead, Lines};

const SIZE: usize = if cfg!(test) { 9 } else { 927 };

fn get_index(name: &str, names: &mut HashMap<String, usize>) -> usize {
    let len = names.len();

    *names.entry(name.to_owned()).or_insert(len)
}

fn get_xy(s: &str) -> (i32, i32) {
    let split = s.split(',').collect::<Vec<_>>();

    (
        split[0].parse::<i32>().unwrap(),
        split[1].parse::<i32>().unwrap(),
    )
}

fn find_pivot(name: usize, matrix: &[Vec<i32>]) -> usize {
    for (y, line) in matrix.iter().enumerate().rev() {
        if line[name] != 0 {
            return y;
        }
    }

    panic!();
}

fn reduce(factor: i32, line: &mut [i32], pos: &mut (i32, i32)) {
    if factor > 1 {
        for v in line.iter_mut() {
            *v /= factor;
        }

        pos.0 /= factor;
        pos.1 /= factor;
    }
}

fn gcd(a: i32, b: i32) -> i32 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

fn gauss_with_pgcd_reduction(matrix: &mut [Vec<i32>], positions: &mut [(i32, i32)]) {
    let mut pivot_line = 0;

    for column in 0..SIZE {
        if let Some(found) = (pivot_line..matrix.len()).find(|&line| matrix[line][column] != 0) {
            matrix.swap(pivot_line, found);
            positions.swap(pivot_line, found);

            let pivot = matrix[pivot_line][column];

            for j in found + 1..matrix.len() {
                let p = matrix[j][column];

                if p == 0 {
                    continue;
                }

                positions[j] = (
                    pivot * positions[j].0 - p * positions[pivot_line].0,
                    pivot * positions[j].1 - p * positions[pivot_line].1,
                );

                let mut factor = gcd(positions[j].0, positions[j].1);

                matrix[j][column] = 0;

                for i in column + 1..SIZE {
                    let v = pivot * matrix[j][i] - p * matrix[pivot_line][i];

                    matrix[j][i] = v;

                    factor = gcd(factor, v);
                }

                reduce(factor, &mut matrix[j][column + 1..], &mut positions[j]);
            }

            pivot_line += 1;
        }
    }
}

fn compute_name(name: usize, matrix: &[Vec<i32>], positions: &[(i32, i32)]) -> (i32, i32) {
    let pivot = find_pivot(name, matrix);
    let mut ret = positions[pivot];

    for i in name + 1..SIZE {
        let multiplier = matrix[pivot][i];

        if multiplier != 0 {
            let pos = compute_name(i, matrix, positions);

            ret.0 -= multiplier * pos.0;
            ret.1 -= multiplier * pos.1;
        }
    }

    (ret.0 / matrix[pivot][name], ret.1 / matrix[pivot][name])
}

fn resolve<T>(lines: Lines<T>) -> ((i32, i32), (i32, i32))
where
    T: BufRead,
{
    let mut names: HashMap<String, usize> = HashMap::new();

    let mut matrix = vec![];
    let mut positions = vec![];

    for line in lines {
        let line = line.unwrap();
        let split = line.split_whitespace().collect::<Vec<_>>();

        let name = get_index(split[0], &mut names);

        match split[2] {
            "at" => {
                // at
                let (x, y) = get_xy(split[3]);
                let mut line = vec![0; SIZE];

                line[name] = 1;

                matrix.push(line);
                positions.push((x, y));
            }
            "between" => {
                // middle
                let a = get_index(split[3], &mut names);
                let b = get_index(split[5], &mut names);

                let mut line = vec![0; SIZE];

                line[name] = 2;
                line[a] = -1;
                line[b] = -1;

                matrix.push(line);
                positions.push((0, 0));
            }
            _ => {
                // from
                let (dx, dy) = get_xy(split[2]);
                let from = get_index(split[4], &mut names);

                let mut line = vec![0; SIZE];

                line[name] = 1;
                line[from] = -1;

                matrix.push(line);
                positions.push((dx, dy));
            }
        }
    }

    gauss_with_pgcd_reduction(&mut matrix, &mut positions);

    let shovel = names.get("SHOVEL").unwrap();
    let p1 = compute_name(*shovel, &matrix, &positions);

    let p2 = if let Some(&x) = names.get("X") {
        compute_name(x, &matrix, &positions)
    } else {
        (0, 0)
    };

    (p1, p2)
}

#[test]
fn check() {
    const TEST: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()), ((10185, 13797), (0, 0)));
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);

    (
        format!("{},{}", solution.0 .0, solution.0 .1),
        format!("{},{}", solution.1 .0, solution.1 .1),
    )
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
