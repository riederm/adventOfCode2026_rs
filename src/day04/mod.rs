use core::panic;
use std::collections::HashSet;

struct Sequence(Vec<char>);

impl Sequence {
    fn test(&self, pattern: &[char]) -> bool {
        for (idx, c) in self.0.iter().enumerate() {
            if *c != '?' && *c != pattern[idx % pattern.len()] {
                return false;
            }
        }
        true
    }

    fn solve3(&self) -> usize {
        // try to find a pattern of len `pat_len`
        for pat_len in 1..=self.0.len() {
            let mut pattern = Vec::new();
            //find a char that works for pos after pos
            for pos in 0..pat_len {
                // look at every `pos` character in the sequence and see if we can find
                // a unique candidate
                // e.g. seq[3], seq[6], seq[9], ...
                let candidates = self
                    .0
                    .iter()
                    .skip(pos)
                    .step_by(pat_len)
                    .filter(|it| **it != '?')
                    .collect::<HashSet<_>>();

                match candidates.len() {
                    0 => pattern.push('r'),                                     // only ?
                    1 => pattern.push(*candidates.into_iter().next().unwrap()), // 1 char (hit!)
                    _ => break, // more chars found, conflict
                }
            }

            //test the pattern
            if pattern.len() > 0 && self.test(&pattern) {
                return pattern.len();
            }
        }
        panic!("end?")
    }
}

fn solve(input: &str) -> usize {
    let mut sum = 0;
    for s in input.lines().map(|it| Sequence(it.chars().collect())) {
        sum += s.solve3();
    }
    sum
}

#[cfg(test)]
mod tests {
    use iter_tools::Itertools;

    use super::*;

    #[test]
    fn part1() {
        let sum: usize = include_str!("input.txt")
            .lines()
            .map(|line| Sequence(line.chars().collect()))
            .map(|s| s.solve3())
            .sum();

        assert_eq!(sum, 8101);
    }

    #[test]
    fn part2() {
        let s = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
        assert_eq!(solve(&s), 16);

        let s = include_str!("input.txt").lines().join("");
        assert_eq!(solve(&s), 1628);
    }
}
