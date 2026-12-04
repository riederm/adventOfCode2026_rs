use core::panic;

use iter_tools::Itertools;


type Color = usize;
const R: Color = 0;
const O: Color = 1;
const Y: Color = 2;
const G: Color = 3;
const B: Color = 4;
const V: Color = 5;
const LEN: usize = 6;
const PATTERN: [Color; LEN] = [R, O, Y, G, B, V];
const PATTERN_STR: &str = "roygbv";

type Matrix = [[Color; LEN]; LEN];

trait GetDistance {
    fn get_distance(self, from: char, to: char) -> usize;
}

impl GetDistance for Matrix {
    fn get_distance(self, from: char, to: char) -> usize {
        self[key(from)][key(to)]
    }
}

fn distances() -> Matrix {
    let mut distance: Matrix = [[0; LEN]; LEN];
    for f in 0..LEN {
        for t in 0..LEN {
            let from = PATTERN[f];
            let to = PATTERN[t];

            if to <= from {
                distance[f][t] = (LEN - from - 1) + to + 1;
            } else {
                distance[f][t] = to - from;
            }
        }
    }
    distance
}

fn key(c: char) -> usize {
    match c {
        'r' => R,
        'o' => O,
        'y' => Y,
        'g' => G,
        'b' => B,
        'v' => V,
        _ => panic!("unknown color {c}"),
    }
}

fn day01() -> usize {
    let mut d = 0;

    let program = format!("r{}", include_str!("input.txt"));
    let distances = distances();

    for (from, to) in program.chars().into_iter().tuple_windows() {
        d += distances.get_distance(from, to);
    }
    d
}
fn day02() -> usize {
    let program = include_str!("input.txt");
    let distance = distances();

    //add starting r
    let program = format!("r{program}");

    // frequency of each color
    let mut freq = [0; LEN];
    for c in program.chars().map(|it| key(it)) {
        freq[c] += 1;
    }

    let mut d = 0;
    let mut from = 'r';
    while freq.iter().any(|it| *it > 0) {
        // see how many rounds to the same color
        d += (freq[key(from)] - 1) * LEN;
        // clear this color
        freq[key(from)] = 0;

        // find max distance which is still there
        if let Some(to) = PATTERN_STR
            .chars()
            .filter(|c| freq[key(*c)] > 0)
            .max_by_key(|color| distance.get_distance(from, *color))
        {
            // is it still there?
            d += distance.get_distance(from, to);
            from = to;
        };
    }

    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        eprintln!("day01 {}", day01());
    }

    #[test]
    fn part2() {
        eprintln!("day02 {}", day02());
    }
}
