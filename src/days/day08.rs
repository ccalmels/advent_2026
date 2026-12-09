use std::io::{BufRead, Lines};

fn root_quadratic(sum: usize) -> usize {
    // n2 * n - 2 * sum = 0
    let delta = 1f64 - 4f64 * 1f64 * (-2f64 * sum as f64);

    ((-1f64 + delta.sqrt()) / 2f64) as usize
}

fn get_ranges(step: usize, seed_len: usize) -> ((usize, usize), (usize, usize)) {
    let start = seed_len + ((step + 1) * step) / 2;
    let end = start + step;

    ((step, 2 * step), (start, end))
}

#[test]
fn check_get_ranges() {
    assert_eq!(get_ranges(0, 5), ((0, 0), (5, 5)));
    assert_eq!(get_ranges(1, 5), ((1, 2), (6, 7)));
    assert_eq!(get_ranges(8, 5), ((8, 16), (41, 49)));
    assert_eq!(get_ranges(10, 5), ((10, 20), (60, 70)));
}

fn get_password(start: usize, end: usize, seed: &[u8]) -> Vec<u8> {
    let seed_len = seed.len();

    if start < seed_len {
        let n = end.min(seed_len - 1);
        let mut ret = seed[start..=n].to_vec();

        if end > seed_len - 1 {
            ret.extend(get_password(n + 1, end, seed));
        }

        return ret;
    }

    let n = root_quadratic(start - seed_len);
    let (mut source, mut dest) = get_ranges(n, seed_len);

    let ranges = std::iter::from_fn(move || {
        if dest.0 > end {
            None
        } else {
            let delta = (start.max(dest.0) - dest.0, dest.1 - end.min(dest.1));
            let ret = (source.0 + delta.1, source.1 - delta.0);

            source = (source.0 + 1, source.1 + 2);
            dest = (dest.1 + 1, dest.1 + 1 + source.0);

            Some(ret)
        }
    });

    ranges
        .flat_map(|range| get_password(range.0, range.1, seed).into_iter().rev())
        .collect::<Vec<_>>()
}

fn resolve<T>(mut lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let seed = lines.next().unwrap().unwrap().as_bytes()[6..].to_vec();
    let start1 = lines.next().unwrap().unwrap()[16..]
        .parse::<usize>()
        .unwrap()
        - 1;
    let start2 = start1 + 100000000000000;
    let length = lines.next().unwrap().unwrap()[17..]
        .parse::<usize>()
        .unwrap();

    let p1 = get_password(start1, start1 + length - 1, &seed);
    let p2 = get_password(start2, start2 + length - 1, &seed);

    (
        str::from_utf8(&p1).unwrap().to_owned(),
        str::from_utf8(&p2).unwrap().to_owned(),
    )
}

#[test]
fn check() {
    const TEST: &str = "Seed: abcde
Password start: 60
Password length: 8";
    use std::io::Cursor;

    assert_eq!(
        resolve(Cursor::new(TEST).lines()),
        (String::from("dceacbed"), String::from("edebcaac"))
    );
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);
    (solution.0, solution.1.to_string())
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
