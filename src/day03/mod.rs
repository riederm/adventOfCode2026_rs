use std::{collections::{HashSet, hash_set::Iter}, ops};

#[derive(Copy, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Vec2D(i32, i32);

impl Vec2D {
    fn from(from: &Vec2D, to: &Vec2D) -> Self {
        Vec2D(to.0 - from.0, to.1 - from.1)
    }

    fn turn(&self, clock: bool) -> Vec2D {
        if clock {
            Vec2D(self.1, -self.0)
        } else {
            Vec2D(-self.1, self.0)
        }
    }

    fn is_horizontal_or_vertical(&self) -> bool {
        self.0 == 0 || self.1 == 0
    }
}

impl ops::Add<Vec2D> for &Vec2D {
    type Output = Vec2D;

    fn add(self, rhs: Vec2D) -> Self::Output {
        Vec2D(self.0 + rhs.0, self.1 + rhs.1)
    }
}

struct Map(HashSet<Vec2D>);
impl Map {
    fn is_block(&self, vec: &Vec2D) -> bool {
        self.0.contains(vec)
    }

    fn points(&self) -> Iter<'_, Vec2D> {
        self.0.iter()
    }
}

struct Squares(HashSet<[Vec2D; 4]>);

impl Squares {
    fn add_unique(&mut self, mut square: [Vec2D; 4]) {
        square.sort();
        self.0.insert(square);
    }
}

fn part1(allow_all: bool) -> usize {
    let input = include_str!("input.txt");

    let map = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_,c)| *c=='#')
                .map(move |(x, _)| (x, y))
        }).map(|(x,y)| Vec2D(x as i32,y as i32))
        .collect::<HashSet<_>>();

    let map = Map(map);
    let mut squares = Squares(HashSet::new());

    let mut points = map.points();
    while let Some(p1) = points.next() {
        // try this against all others
        for p2 in points.clone() {
            let v = Vec2D::from(p1, p2);
            if !allow_all && !v.is_horizontal_or_vertical() {
                //part 1, only allow horizontal/vertical vec
                continue;
            }
            for dir in [true, false] {
                // try the left turns
                let p3 = p2 + v.turn(dir);
                let p4 = &p3 + v.turn(dir).turn(dir);

                if map.is_block(&p3) && map.is_block(&p4) {
                    squares.add_unique([*p1, *p2, p3, p4]);
                }
            }
        }
    }

    squares.0.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test1() {
        assert_eq!(343, part1(false));
    }

    #[test]
    fn test2() {
        assert_eq!(1413, part1(true));
    }
}
