use std::collections::HashMap;

use eyre::Result;

const MODULO: usize = 6;

fn steps_to(acc: usize, n: usize) -> usize {
    let rel = acc.rem_euclid(MODULO) as isize;
    let res = (n as isize - rel).rem_euclid(MODULO as isize);

    if res == 0 { MODULO } else { res as usize }
}

fn count<I>(input: I) -> HashMap<usize, usize>
where
    I: IntoIterator<Item = usize>,
{
    let mut map = HashMap::new();

    for i in input {
        map.entry(i).and_modify(|e| *e += 1).or_insert(1);
    }

    map
}

fn translate(input: &str) -> impl Iterator<Item = usize> {
    input.trim().chars().map(|x| match x {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    })
}

pub fn part1(input: &str) -> Result<usize> {
    let res = translate(input).fold(0, |acc, n| acc + steps_to(acc, n));

    Ok(res)
}

pub fn part2(input: &str) -> Result<usize> {
    let mut acc = 0;
    let mut counter = count(translate(input));

    while let Some((key, steps)) = counter
        .keys()
        .map(|&n| (n, steps_to(acc, n)))
        .max_by_key(|&(_, steps)| steps)
    {
        let new_count = counter[&key] - 1;

        if new_count == 0 {
            counter.remove(&key);
        } else {
            counter.insert(key, new_count);
        }

        acc += steps;
    }

    Ok(acc)
}

#[test]
fn example() {
    assert_eq!(part1("obbvb").unwrap(), 16);
    assert_eq!(part1("roygbv").unwrap(), 11);
    assert_eq!(part1("vbgyor").unwrap(), 30);
    assert_eq!(part1("vvvvvv").unwrap(), 35);

    assert_eq!(part2("rybryb").unwrap(), 32);
    assert_eq!(part2("vrvbvg").unwrap(), 33);
    assert_eq!(part2("groovyyoyo").unwrap(), 55);
    assert_eq!(part2("roygbvroygbvroygbv").unwrap(), 103);
}
