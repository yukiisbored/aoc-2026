use std::fs;

use eyre::Result;

fn main() -> Result<()> {
    let input = fs::read_to_string("in.txt")?;
    let res = aoc_2026::day1::part2(&input)?;
    println!("{res}");
    Ok(())
}
