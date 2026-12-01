use std::collections::HashMap;

use eyre::Result;
use itertools::Itertools;

pub fn part1(input: &str) -> Result<usize> {
    let res = input
        .lines()
        .map(str::parse::<usize>)
        .process_results(|it| {
            let mut freq: HashMap<usize, usize> = HashMap::new();

            for k in it {
                if let Some(v) = freq.get_mut(&k) {
                    *v += 1;
                } else {
                    freq.insert(k, 1);
                }
            }

            freq.iter()
                .sorted_by(|a, b| Ord::cmp(b.1, a.1))
                .take(3)
                .fold(1, |acc, e| acc * e.0)
        });

    Ok(res?)
}

#[test]
fn example() {
    static INPUT: &str = "57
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
    assert_eq!(part1(INPUT).unwrap(), 186276);
}
