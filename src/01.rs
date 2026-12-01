use std::{cmp::Ordering, collections::HashMap};

use eyre::Result;
use itertools::Itertools;

fn solve<F>(cmp: F, input: &str) -> Result<usize>
where
    F: FnMut(&(&usize, &usize), &(&usize, &usize)) -> Ordering,
{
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
                .sorted_by(cmp)
                .take(3)
                .fold(1, |acc, e| acc * e.0)
        });

    Ok(res?)
}

pub fn part1(input: &str) -> Result<usize> {
    solve(|a, b| Ord::cmp(b.1, a.1), input)
}

pub fn part2(input: &str) -> Result<usize> {
    solve(|a, b| Ord::cmp(a.1, b.1), input)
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
    assert_eq!(part2(INPUT).unwrap(), 193050);
}
