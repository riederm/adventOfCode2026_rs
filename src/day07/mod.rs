use std::collections::{HashMap, HashSet};

use iter_tools::Itertools;
use multimap::MultiMap;

type Vec2D = (i32, i32);

#[derive(Debug, Clone, Eq,PartialEq)]
enum Position {
    Abs(Vec2D),
    Relative(String, Vec2D),
    Between(String, String),
}

fn parse(input: &str) -> Vec<(String, Position)> {
    let mut positions = vec![];
    for l in input.lines() {
        let segments = l.split_whitespace().collect_vec();
        let pos = match segments[2] {
            "at" => Position::Abs(
                segments[3]
                    .split_once(",")
                    .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
                    .unwrap(),
            ),
            "between" => Position::Between(segments[3].to_string(), segments[5].to_string()),
            _ => Position::Relative(
                segments[4].to_string(),
                segments[2]
                    .split_once(",")
                    .map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))
                    .unwrap(),
            ),
        };
        positions.push((segments[0].to_string(), pos));
    }
    positions
}

fn solve(
    target: &str,
    positions: &mut MultiMap<String, Position>,
    path: &mut HashSet<String>,
    solved_path: &mut Vec<String>
) -> Option<Vec2D> {
    let hints = positions.get_vec(target).cloned()?;

    if !path.insert(target.to_string()) {
        return None; //loop
    }

    let hit = hints
        .iter()
        .flat_map(|pos| match pos {
            Position::Abs(p) => Some(*p),
            Position::Relative(t, offset) => {
                let p = solve(t.as_str(), positions, path, solved_path)?;
                let p = (p.0 + offset.0, p.1 + offset.1);
                positions.insert(t.to_string(), Position::Abs(p));
                Some(p)
            }
            Position::Between(f, t) => {
                let (pf, pt) = (
                    solve(f.as_str(), positions, path, solved_path)?,
                    solve(t.as_str(), positions, path, solved_path)?,
                );
                let half = ((pt.0 - pf.0) / 2, (pt.1 - pf.1) / 2);
                let p = (pf.0 + half.0, pf.1 + half.1);
                positions.insert(t.to_string(), Position::Abs(p));
                Some(p)
            }
        })
        .next(); //get first hit

    // let indent = "  ".repeat(path.len());

    path.remove(target);

    if hit.is_some() {
        solved_path.push(target.to_string());
    }
    
    // print!("{indent}follow {target} ... ");
    // match hit {
    //     Some(it) => {println!("{it:?}")},
    //     None => {println!("-")},
    // }
    hit
}

#[cfg(test)]
mod tests {
    use multimap::MultiMap;

    use super::*;

    #[test]
    fn part1() {
        let mut positions = parse(include_str!("input.txt"))
            .into_iter()
            .collect::<MultiMap<_, _>>();

        let p = solve("SHOVEL", &mut positions, &mut Default::default(), &mut Default::default());
        dbg!(p);

        panic!()
    }

    #[test]
    fn part2() {
        let mut positions = parse(include_str!("input.txt"))
            .into_iter()
            .collect::<MultiMap<_, _>>();


        let all_positions = positions.iter().map(|(a,b)| (a.to_string(), b.clone())).collect::<Vec<_>>();
        // insert duplicates
        for (id, pos) in &all_positions {
            match pos {
                Position::Abs(_) => {},
                Position::Relative(to, _) => {
                    //see if there is another similar postion available

                    all_positions.iter().filter(|(a,b)| a != id && b == pos).for_each(|(a, _)| {
                        // it looks like we are at the same position like a
                        positions.insert(id.to_string(), Position::Relative(a.to_string(), (0,0)));
                        println!("added alias for {id} = {a}");
                    });

                },
                Position::Between(f, _t) => {
                    all_positions.iter().filter(|(a,b)| a != id && b == pos).for_each(|(a, _)| {
                        // it looks like we are at the same position like a
                        positions.insert(id.to_string(), Position::Relative(a.to_string(), (0,0)));
                        println!("added alias for {id} = {a}");
                    });
                },
            }
        }

        // let mut hash = HashSet::new();
        // let mut path = Vec::new();


            


        // //fix inverse positions
        let mut new = vec![];

        for (key, pos) in positions
            .iter_all()
            .flat_map(|(key, values)| values.iter().map(move |v| (key, v)))
        {
            if let Position::Relative(target, p) = pos
                && !positions.contains_key(target)
            {
                new.push((
                    target.clone(),
                    Position::Relative(key.to_string(), (-p.0, -p.1)),
                ));
            }
        }
        positions.extend(new);

        dbg!(solve("X", &mut positions, &mut Default::default(), &mut Default::default()));

        // let all_keys = positions.keys().cloned().collect_vec();
        // for x in all_keys {
        //     //make sure everything is solved
        //     solve(x.as_str(), &mut positions, &mut Default::default(), &mut Default::default());
        // }

        // dbg!(positions.len());
        // let positions = positions.iter_all()
        //     .filter(|(n, _)| !path.contains(*n))
        //     .flat_map(|(_, positions)| positions.iter().flat_map(|pos| {
        //         if let Position::Abs(p) = pos {
        //             Some(p)
        //         }else{
        //             None
        //         }
        //     }))
        //     .collect::<HashSet<_>>();

        // // dbg!(positions.len());

        // for p in &positions{
        //     println!("{:?}", p);
        // }

        // let (min_x, min_y) = positions
        //     .iter()
        //     .fold((i32::MAX, i32::MAX), |(min_x, min_y), (x, y)| {
        //         (min_x.min(*x), min_y.min(*y))
        //     });

        // let (max_x, max_y) = positions
        //     .iter()
        //     .fold((i32::MIN, i32::MIN), |(max_x, max_y), (x, y)| {
        //         (max_x.max(*x), max_y.max(*y))
        //     });

        // dbg!(((min_x, min_y), (max_x, max_y)));

        // let mut buffer = File::create("/tmp/foo.txt").unwrap();

        // for y in min_y..=max_y {
        //     for x in min_x..=max_x {
        //         if positions.contains(&(x, y)) {
        //             buffer.write_all(b"#").unwrap();
        //             // print!("#");
        //         } else {
        //             buffer.write_all(b".").unwrap();
        //         }
        //     }
        //     buffer.write_all(b"\n").unwrap();
        // }

        panic!()
    }
}
