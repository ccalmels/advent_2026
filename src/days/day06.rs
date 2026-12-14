use std::io::{BufRead, Lines};

const IDS_MAX: usize = if cfg!(test) { 10 } else { 2027 };
const SQUARE_SIDE: usize = if cfg!(test) { 3 } else { 41 };
const FIND_ID: usize = if cfg!(test) { 7 } else { 2026 };
const LIGHTS: [(i32, i32); 3] = if cfg!(test) {
    [(11, 20), (10, 22), (12, 20)]
} else {
    [(47, 30), (29, 59), (56, 35)]
};

fn vec_remove(vs: &mut Vec<usize>, value: usize) {
    if let Some(index) = vs.iter().position(|&v| v == value) {
        vs.swap_remove(index);
    }
}

fn vec_common(us: &[usize], vs: &[usize]) -> (usize, usize) {
    for (i, u) in us.iter().enumerate() {
        for (j, v) in vs.iter().enumerate() {
            if u == v {
                return (i, j);
            }
        }
    }

    panic!();
}

fn rotate_90(v: (i32, i32)) -> (i32, i32) {
    (v.1, -v.0)
}

fn find_id(
    (x, y): (usize, usize),
    grid: &mut [[usize; SQUARE_SIDE]; SQUARE_SIDE],
    connections: &mut [Vec<usize>],
) -> usize {
    let id;

    match (x, y) {
        (0, y) => {
            let up = grid[y - 1][0];

            assert_eq!(connections[up].len(), 1);

            id = connections[up].swap_remove(0);

            vec_remove(&mut connections[id], up);
        }
        (x, 0) => {
            let left = grid[0][x - 1];

            assert_eq!(connections[left].len(), 1);

            id = connections[left].swap_remove(0);

            vec_remove(&mut connections[id], left);
        }
        (x, y) => {
            let up = grid[y - 1][x];
            let left = grid[y][x - 1];

            let (i, j) = vec_common(&connections[up], &connections[left]);

            connections[up].swap_remove(i);
            id = connections[left].swap_remove(j);

            vec_remove(&mut connections[id], up);
            vec_remove(&mut connections[id], left);
        }
    }

    grid[y][x] = id;

    id
}

fn resolve<T>(lines: Lines<T>) -> (usize, (i32, i32))
where
    T: BufRead,
{
    let mut connections = vec![vec![]; IDS_MAX];
    let mut grid = [[0; SQUARE_SIDE]; SQUARE_SIDE];
    let mut lights = [(0, 0); IDS_MAX];

    for line in lines {
        let line = line.unwrap();
        let split = line.split(&['-', ',']).collect::<Vec<_>>();

        let light = split[0].parse::<usize>().unwrap();
        let links = split[1..].iter().map(|v| v.parse::<usize>().unwrap());

        for link in links {
            let v = &mut connections[light];

            if !v.contains(&link) {
                v.push(link);
            }

            let v = &mut connections[link];

            if !v.contains(&light) {
                v.push(light);
            }
        }
    }

    // find first corner
    let corner = connections
        .iter()
        .enumerate()
        .find(|(_, v)| v.len() == 2)
        .unwrap()
        .0;

    grid[0][0] = corner;
    grid[0][1] = connections[corner][0];
    grid[1][0] = connections[corner][1];

    connections[corner].clear();
    vec_remove(&mut connections[grid[0][1]], corner);
    vec_remove(&mut connections[grid[1][0]], corner);

    for s in 2..2 * SQUARE_SIDE - 1 {
        let start = (s + 1).saturating_sub(SQUARE_SIDE);
        let end = s.min(SQUARE_SIDE - 1);

        for x in start..=end {
            if x == 0 {
                // resolved last
                continue;
            }
            let y = s - x;
            let id = find_id((x, y), &mut grid, &mut connections);

            lights[id] = (x as i32, y as i32);
        }

        if start == 0 {
            let (x, y) = (0, s);
            let id = find_id((x, y), &mut grid, &mut connections);

            lights[id] = (x as i32, y as i32);
        }
    }

    let p1 = grid[SQUARE_SIDE / 2][SQUARE_SIDE / 2];

    let (expected_v0, expected_v1) = (
        (LIGHTS[1].0 - LIGHTS[0].0, LIGHTS[1].1 - LIGHTS[0].1),
        (LIGHTS[2].0 - LIGHTS[0].0, LIGHTS[2].1 - LIGHTS[0].1),
    );

    let (mut v0, mut v1, mut vfind) = (
        (lights[2].0 - lights[1].0, lights[2].1 - lights[1].1),
        (lights[3].0 - lights[1].0, lights[3].1 - lights[1].1),
        (lights[FIND_ID].0 - lights[1].0, lights[FIND_ID].1 - lights[1].1),
    );

    for i in 0..8 {
        if i == 4 {
            v0 = (v0.1, v0.0);
            v1 = (v1.1, v1.0);
            vfind = (vfind.1, vfind.0);
        }

        if v0 == expected_v0 && v1 == expected_v1 {
            let p2 = (LIGHTS[0].0 + vfind.0, LIGHTS[0].1 + vfind.1);

            return (p1, p2);
        }

        v0 = rotate_90(v0);
        v1 = rotate_90(v1);
        vfind = rotate_90(vfind);
    }

    panic!();
}

#[test]
fn check() {
    const TEST: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()), (6, (12, 22)));
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);

    (
        solution.0.to_string(),
        format!("{},{}", solution.1 .0, solution.1 .1),
    )
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
