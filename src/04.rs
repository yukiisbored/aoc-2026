use std::iter::repeat;

use eyre::Result;
use itertools::Itertools;

fn check(pattern: &str, length: usize) -> Option<usize> {
    let chunks = pattern.chars().chunks(length);
    let mut res: Vec<_> = repeat("?".chars()).flatten().take(length).collect();

    for chunk in &chunks {
        for (i, p) in chunk.enumerate() {
            if res[i] == '?' {
                res[i] = p;
            }

            if p == '?' {
                continue;
            }

            if res[i] != p {
                return None;
            }
        }
    }

    Some(length)
}

fn find(pattern: &str) -> usize {
    let mut length = 1;
    loop {
        if let Some(length) = check(pattern, length) {
            return length;
        }
        length += 1;
    }
}

pub fn part1(input: &str) -> Result<usize> {
    let res = input.lines().map(find).sum();

    Ok(res)
}

pub fn part2(input: &str) -> Result<usize> {
    let res = find(input.replace("\n", "").as_str());

    Ok(res)
}

#[test]
fn example() {
    const PART1_INPUT: &str = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";

    assert_eq!(part1(PART1_INPUT).unwrap(), 16);

    const PART2_INPUT: &str = "rro??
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

    assert_eq!(part2(PART2_INPUT).unwrap(), 16);
}
