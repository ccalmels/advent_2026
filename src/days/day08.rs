use std::io::{BufRead, Lines};

fn generate(seed: &[u8], length: usize) -> Vec<u8> {
    let mut ret = seed.to_vec();
    let mut reader = 0;

    while ret.len() < length {
        let len = reader + 1;

        ret.resize(ret.len() + len, 0);

        let last = ret.len() - 1;

        for i in 0..len {
            ret[last - i] = ret[reader + i];
        }

        reader += 1;
    }

    ret
}

fn square(sum: usize) -> usize {
    // n2 * n - 2 * sum = 0
    let delta = 1f32 - 4f32 * 1f32 * (-2f32 * sum as f32);

    println!("delta: {delta}");

    let x1 = (-1f32 - delta.sqrt()) / 2f32;
    let x2 = (-1f32 + delta.sqrt()) / 2f32;

    println!("x1: {x1} x2: {x2}");

    0
}

fn resolve<T>(mut lines: Lines<T>) -> (String, u32)
where
    T: BufRead,
{
    let seed = lines.next().unwrap().unwrap().as_bytes()[6..].to_vec();
    let start = lines.next().unwrap().unwrap()[16..].parse::<usize>().unwrap() - 1;// + 100000000000000;
    let length = lines.next().unwrap().unwrap()[17..].parse::<usize>().unwrap();

//    println!("{seed:?} {start} {length}");

    let mut reader = 0;
    let mut writer = seed.len();

    let mut parts = vec![];

    square(start + length - seed.len());
    println!("racine: {}", (2f32 * start as f32).sqrt());

    let mut counter = 0;

    while writer < start + length {
        //println!("{reader}[{}] => {writer}", reader + 1);

        parts.push((writer, reader, reader + 1));

        println!("{reader} {}", writer - seed.len());

        reader += 1;
        writer += reader;
    }

    println!("need to generate {} {}", 2 * reader - 1, reader - 1);

    return ("".to_owned(), 0);
    //    println!("parts: {parts:?}");

    let extended_seed = generate(&seed, 2 * reader - 1);

    return (String::from(""), 0);

    //    println!("e: {}", str::from_utf8(&extended_seed).unwrap());

    let mut part = parts.pop().unwrap();

    let p1 = (start..start + length).rev().map(|v| {
        if v < part.0 {
            part = parts.pop().unwrap();
        }

        let delta = (part.0 + part.1) - v;

        extended_seed[part.2 + delta - 1]
    }).collect::<Vec<_>>();

    let p1 = p1.into_iter().rev().collect::<Vec<_>>();

    (str::from_utf8(&p1).unwrap().to_owned(), 0)
}

#[test]
fn check() {
    const TEST: &str = "Seed: abcde
Password start: 60
Password length: 8";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()), (String::from("dceacbed"), 0));
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);
    (solution.0, solution.1.to_string())
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
