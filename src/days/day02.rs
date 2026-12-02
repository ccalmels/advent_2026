use std::io::{BufRead, Lines};

fn resolve<T>(lines: Lines<T>) -> (Vec<u32>, Vec<u32>)
where
    T: BufRead,
{
    let (mut p1s, mut p2s) = (vec![], vec![]);

    for line in lines {
        let line = line.unwrap();
        let (mut p1, mut p2) = (0, 0);
        let mut current = 0;
        let mut occurences = [0; 6];

        for c in line.as_bytes() {
            let index = match c {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => panic!(),
            };

            if index > current {
                p1 += index - current;
            } else {
                p1 += 6 + index - current;
            }

            current = index;

            occurences[index as usize] += 1;
        }

        p1s.push(p1);

        current = 0;

        for index in (0..6).rev() {
            let index = (index + 1) % 6;
            let nb = occurences[index as usize];

            if nb > 0 {
                if index > current {
                    p2 += (index - current) + (nb - 1) * 6;
                } else {
                    p2 += (6 + index - current) + (nb - 1) * 6;
                }

                current = index;
            }
        }

        p2s.push(p2);
    }

    (p1s, p2s)
}

#[test]
fn check() {
    const TEST: &str = "obbvb
roygbv
vbgyor
vvvvvv";
    use std::io::Cursor;

    assert_eq!(resolve(Cursor::new(TEST).lines()).0, vec![16, 11, 30, 35]);

    const TEST2: &str = "rybryb
vrvbvg
groovyyoyo
roygbvroygbvroygbv";
    assert_eq!(resolve(Cursor::new(TEST2).lines()).1, vec![32, 33, 55, 103]);
}

fn resolve_string<T>(lines: Lines<T>) -> (String, String)
where
    T: BufRead,
{
    let solution = resolve(lines);

    (
        solution
            .0
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(","),
        solution
            .1
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>()
            .join(","),
    )
}

inventory::submit! { advent_2026::Day::new(file!(), resolve_string) }
