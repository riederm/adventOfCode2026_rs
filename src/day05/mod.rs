use core::panic;
use std::collections::HashSet;

use iter_tools::Itertools;

use crate::day05::Command::{Append, Backspace, Div, Mul, Oct, Replace};

#[derive(PartialEq, Clone, Hash, Eq)]
enum Command {
    Append(char),        //[A]
    Mul(i64),            //[*A]
    Div(i64),            //[/A]
    Replace(char, char), //[A->B]
    Oct,                 //[oct]
    Backspace,           //[bksp]
}

#[derive(Clone)]
struct Microwave(Vec<char>);

impl Microwave {
    fn apply(&mut self, cmd: &Command) {
        match cmd {
            Append(c) => {
                if self.value() == 0 {
                    self.0.clear();
                }
                self.0.push(*c)
            }
            Mul(mul) => self.0 = (self.value() * mul).to_string().chars().collect(),
            Div(div) => self.0 = (self.value() / div).to_string().chars().collect(),
            Replace(from, to) => self.0.iter_mut().for_each(|it| {
                if it == from {
                    *it = *to;
                }
            }),
            Oct => self.0 = format!("{:o}", self.value()).chars().collect(),
            Backspace => {
                self.0.pop();
                if self.0.is_empty() {
                    self.0.push('0');
                }
            }
        };
    }

    fn value(&self) -> i64 {
        self.0.iter().join("").parse().unwrap()
    }
}

fn solve(
    mw: Microwave,
    numbers: &mut HashSet<i64>,
    cmds: &[Command],
    depth: usize,
    invest_known_numbers: bool,
) {
    if !numbers.insert(mw.value()) && !invest_known_numbers {
        return;
    }

    if depth > 0 {
        for cmd in cmds {
            let mut next = mw.clone();
            next.apply(cmd);
            if next.0.len() <= 4 {
                solve(next, numbers, cmds, depth - 1, invest_known_numbers);
            }
        }
    }
}

fn parse(input: &str) -> Vec<Command> {
    input
        .split_whitespace()
        .map(|it| it.chars().collect_vec())
        .map(|it| match (it[1], it[2], it.get(4)) {
            (v, ']', _) => Append(v),
            ('o', _, _) => Oct,
            ('b', _, _) => Backspace,
            ('*', v, _) => Mul(format!("{v}").parse().unwrap()),
            ('/', v, _) => Div(format!("{v}").parse().unwrap()),
            (f, '-', Some(t)) => Replace(f, *t),
            _ => panic!("what is '{:?}'?", it),
        })
        .collect()
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn part1() {
        let mw = Microwave(vec!['0']);
        let mut numbers = HashSet::new();

        let cmds = parse(include_str!("input.txt"));
        solve(mw, &mut numbers, &cmds, 3, true);

        assert_eq!(14845i64, numbers.iter().sum());
    }

    #[test]
    fn part2() {
        let mw = Microwave(vec!['0']);
        let mut numbers = HashSet::new();

        let cmds = parse(include_str!("input.txt"));
        solve(mw, &mut numbers, &cmds, usize::MAX, false);

        assert_eq!(42224328i64, numbers.iter().sum());
    }
}
