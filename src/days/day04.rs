use std::io::{BufRead, Lines};

fn colors_match(colors: &[u8], n: usize) -> bool {
    let mut matcher = vec![0xff; n];

    for chunk in colors.chunks(n) {
        for (a, b) in matcher.iter_mut().zip(chunk) {
            *a &= b;

            if *a == 0 {
                return false;
            }
        }
    }
    true
}

fn instructions_number(colors: &[u8]) -> usize {
    for n in 1..=colors.len() {
        if colors_match(colors, n) {
            return n;
        }
    }

    unreachable!();
}

fn resolve<T>(lines: Lines<T>) -> (usize, usize)
where
    T: BufRead,
{
    let mut p1 = 0;
    let mut giant_barcode = vec![];

    for line in lines {
        let line = line.unwrap();
        let colors = line.as_bytes().iter().map(|b| match b {
            b'r' => 1 << 0,
            b'o' => 1 << 1,
            b'y' => 1 << 2,
            b'g' => 1 << 3,
            b'b' => 1 << 4,
            b'v' => 1 << 5,
            b'?' => 0xff,
            _ => panic!(),
        });

        let n = giant_barcode.len();

        giant_barcode.extend(colors);

        p1 += instructions_number(&giant_barcode[n..]);
    }

    let p2 = instructions_number(&giant_barcode);

    (p1, p2)
}

#[test]
fn check() {
    const TEST: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()).0, 16);

    const TEST2: &str = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    assert_eq!(resolve(Cursor::new(TEST2).lines()).1, 16);
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);
    (solution.0.to_string(), solution.1.to_string())
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
