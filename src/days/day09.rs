use std::collections::HashMap;

use anyhow::Result;

pub fn run(input: &str, part: u8) -> Result<()> {
    let r = match part {
        1 => part1(input),
        2 => part2(input),
        _ => anyhow::bail!("Invalid part: {}", part),
    };
    println!("{}", r?);
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Point {
    x: i64,
    y: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct UnorderedPointPair(Point, Point);

impl UnorderedPointPair {
    fn new(p1: Point, p2: Point) -> Self {
        if p1 <= p2 {
            UnorderedPointPair(p1, p2)
        } else {
            UnorderedPointPair(p2, p1)
        }
    }
}

fn compute_area(p1: &Point, p2: &Point) -> i64 {
    ((p1.x - p2.x).abs() + 1) * ((p1.y - p2.y).abs() + 1)
}

fn part1(input: &str) -> Result<i64> {
    let points = parse_input(input)?;
    
    let mut pairs: HashMap<UnorderedPointPair, i64> = HashMap::new();
    for p1 in points.iter() {
        for p2 in points.iter() {
            if p1 != p2 {
                let pair = UnorderedPointPair::new(*p1, *p2);
                if !pairs.contains_key(&pair) {
                    let area = compute_area(p1, p2);
                    pairs.insert(pair, area);
                }
            }
        }
    }
    
    let mut pairs: Vec<_> = pairs.into_iter().collect();
    pairs.sort_by_key(|(_, area)| std::cmp::Reverse(*area));
    
    let max_area = pairs.first().map(|(_, area)| *area).unwrap_or(0);
    Ok(max_area)
}

fn part2(_input: &str) -> Result<i64> {
    Ok(0)
}

fn parse_input(input: &str) -> Result<Vec<Point>> {
    let mut points = Vec::new();
    for line in input.lines() {
        let (x, y) = line.split_once(',').unwrap();
        points.push(Point { x: x.parse::<i64>()?, y: y.parse::<i64>()? });
    }
    Ok(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
7,1
11,1
11,7
9,7
9,5
2,5
2,3
7,3";

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 50);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 0);
        Ok(())
    }
}

