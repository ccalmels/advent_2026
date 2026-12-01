use std::collections::HashMap;
use std::io::{BufRead, Lines};

fn resolve<T>(lines: Lines<T>) -> (u32, u32)
where
    T: BufRead,
{
    let mut supplies: HashMap<u32, u32> = HashMap::new();

    for line in lines {
        let id = line.unwrap().parse::<u32>().unwrap();

        *supplies.entry(id).or_default() += 1;
    }

    let mut pairs = supplies.into_iter().collect::<Vec<_>>();

    pairs.sort_unstable_by_key(|a| a.1);

    (
        pairs.iter().rev().take(3).fold(1, |acc, (id, _)| acc * id),
        pairs.iter().take(3).fold(1, |acc, (id, _)| acc * id),
    )
}

#[test]
fn check() {
    const TEST: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()), (186276, 193050));
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);
    (solution.0.to_string(), solution.1.to_string())
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
