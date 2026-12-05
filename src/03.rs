use std::collections::HashSet;

use eyre::Result;
use frozenset::{Freeze, FrozenSet};

type Point = (isize, isize);

fn parse(field: &str) -> HashSet<Point> {
    let mut x = 0;
    let mut y = 0;

    let mut res = HashSet::new();
    for n in field.chars() {
        match n {
            '#' => {
                res.insert((x, y));
                ()
            }
            '\n' => {
                y += 1;
                x = 0;
                continue;
            }
            _ => (),
        }

        x += 1;
    }

    return res;
}

fn square_points(p: Point, q: Point) -> FrozenSet<Point> {
    let d = (q.0 - p.0, q.1 - p.1);

    let mut res = HashSet::new();

    res.insert(p);
    res.insert(q);
    res.insert((p.0 - d.1, p.1 + d.0));
    res.insert((q.0 - d.1, q.1 + d.0));

    return res.freeze();
}

pub fn part1(input: &str) -> Result<usize> {
    let points = parse(input);

    let mut squares = HashSet::new();

    for p in &points {
        for q in &points {
            if p == q || q.0 <= p.0 || q.1 != p.1 {
                continue;
            }

            let ps = square_points(*p, *q);

            if ps.iter().all(|p| points.contains(p)) {
                squares.insert(ps);
            }
        }
    }

    Ok(squares.iter().count())
}

pub fn part2(input: &str) -> Result<usize> {
    let points = parse(input);

    let mut squares = HashSet::new();

    for p in &points {
        for q in &points {
            if p == q {
                continue;
            }

            let ps = square_points(*p, *q);

            if ps.iter().all(|p| points.contains(p)) {
                squares.insert(ps);
            }
        }
    }

    Ok(squares.iter().count())
}

#[test]
fn example() {}
