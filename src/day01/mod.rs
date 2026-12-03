use std::collections::HashMap;

fn day01() -> (u64, u64) {
    let mut counts = HashMap::new();
    include_str!("input.txt")
        .lines()
        .map(|it| u64::from_str_radix(it, 10).unwrap())
        .for_each(|id| {
            let e = counts.entry(id).or_insert(0u64);
            *e += 1;
        });

    let mut counts = counts.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, count)| *count);

    let most = counts.pop().unwrap().0 * counts.pop().unwrap().0 * counts.pop().unwrap().0;
    let least = counts.remove(0).0 * counts.remove(0).0 * counts.remove(0).0;

    (most, least)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        eprintln!("part1: {}", day01().0);
    }

    #[test]
    fn part2() {
        eprintln!("part2: {}", day01().1);
    }
}
