use std::collections::HashSet;

use eyre::{Ok, Result};
use itertools::{chain, fold, iproduct};
use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "05.pest"]
struct MicrowaveParser;

#[derive(Debug, Eq, PartialEq, Hash)]
enum Command {
    Value(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

fn perform_command(state: usize, command: &&Command) -> usize {
    match command {
        Command::Value(v) => state * 10 + v,
        Command::Multiply(v) => state * v,
        Command::Divide(v) => state / v,
        Command::Replace(a, b) => format!("{state}")
            .replace(format!("{a}").as_str(), format!("{b}").as_str())
            .parse()
            .unwrap(),
        Command::Octal => format!("{state:o}").parse().unwrap(),
        Command::Backspace => state / 10,
    }
}

fn parse_microwave(input: &str) -> Result<HashSet<Command>> {
    let top_level = MicrowaveParser::parse(Rule::microwave, input)?;

    use pest::iterators::Pair;

    fn parse_button(pair: Pair<Rule>) -> Command {
        match pair.as_rule() {
            Rule::octalBtn => Command::Octal,
            Rule::backspaceBtn => Command::Backspace,
            Rule::multiplyBtn => {
                let value = pair.into_inner().as_str().parse().unwrap();
                Command::Multiply(value)
            }
            Rule::divideBtn => {
                let value = pair.into_inner().as_str().parse().unwrap();
                Command::Divide(value)
            }
            Rule::valueBtn => {
                let value = pair.into_inner().as_str().parse().unwrap();
                Command::Value(value)
            }
            Rule::replaceBtn => {
                let mut pairs = pair.into_inner();
                let a = pairs.next().unwrap().as_str().parse().unwrap();
                let b = pairs.next().unwrap().as_str().parse().unwrap();
                Command::Replace(a, b)
            }
            _ => unreachable!(),
        }
    }

    let mut res = HashSet::new();

    for e in top_level {
        match e.as_rule() {
            Rule::btn => {
                let p = e.into_inner().next().unwrap();
                res.insert(parse_button(p));
                ()
            }
            Rule::EOI => (),
            _ => unreachable!(),
        }
    }

    Ok(res)
}

pub fn part1(input: &str) -> Result<usize> {
    let buttons = parse_microwave(input)?;

    let mut res = HashSet::new();
    for v in chain![
        iproduct!(buttons.iter(), buttons.iter(), buttons.iter()).map(|(i, j, k)| vec![i, j, k]),
        iproduct!(buttons.iter(), buttons.iter()).map(|(i, j)| vec![i, j]),
        buttons.iter().map(|i| vec![i])
    ] {
        let k = fold(&v, 0, perform_command);
        res.insert(k);
    }

    Ok(res.iter().sum())
}

fn brute(buttons: &HashSet<Command>) -> HashSet<usize> {
    let mut seen = HashSet::from([0]);
    let mut new = HashSet::from([0]);
    while !new.is_empty() {
        let mut next = HashSet::new();
        for n in &new {
            for b in buttons {
                let state = perform_command(*n, &b);
                if state <= 9999 && !seen.contains(&state) {
                    next.insert(state);
                    seen.insert(state);
                }
            }
        }
        new = next;
    }

    seen
}

pub fn part2(input: &str) -> Result<usize> {
    let buttons = parse_microwave(input)?;
    let seen = brute(&buttons);
    Ok(seen.iter().sum())
}

#[test]
fn example() {
    const INPUT: &str = "
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    assert_eq!(part1(INPUT).unwrap(), 4268);
    assert_eq!(part2(INPUT).unwrap(), 35332647);
}
