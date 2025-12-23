use std::collections::{HashMap, HashSet};

use anyhow::Result;
use crate::utils::VirtualMap;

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

fn part2(input: &str) -> Result<i64> {
    let points = parse_input(input)?;
    
    let mut map: VirtualMap<char> = VirtualMap::new('.', None);
    for p in &points {
        map.set(p.x, p.y, '#');
    }

    // Build ordered path of segments
    let start = points[0];
    let mut current = start;
    let mut visited: HashSet<Point> = HashSet::new();
    visited.insert(current);
    let mut segments: Vec<(Point, Point)> = Vec::new();
    
    loop {
        let candidates: Vec<&Point> = points.iter()
            .filter(|p| **p != current && !visited.contains(p))
            .filter(|p| p.x == current.x || p.y == current.y)
            .collect();
        
        let next = candidates.iter()
            .min_by_key(|p| (p.x - current.x).abs() + (p.y - current.y).abs());
        
        match next {
            Some(&p) => {
                segments.push((current, *p));
                fill_path(&mut map, current, *p);
                visited.insert(*p);
                current = *p;
            }
            None => {
                segments.push((current, start));
                fill_path(&mut map, current, start);
                break;
            }
        }
    }

    // Compute signed area to determine polygon orientation (shoelace formula)
    // In screen coords (y down): positive = clockwise, negative = counterclockwise
    let mut signed_area = 0i64;
    for (from, to) in &segments {
        signed_area += from.x * to.y - to.x * from.y;
    }
    let is_clockwise = signed_area > 0;
    
    // Find a seed point inside the polygon by walking along segments
    // and checking one step perpendicular toward interior
    let mut seed: Option<(i64, i64)> = None;
    'outer: for (from, to) in &segments {
        let dx = (to.x - from.x).signum();
        let dy = (to.y - from.y).signum();
        let (perp_dx, perp_dy) = if is_clockwise {
            (-dy, dx)   // right side (interior for clockwise)
        } else {
            (dy, -dx)   // left side (interior for counterclockwise)
        };
        
        // Walk along the segment looking for an interior point
        let mut x = from.x;
        let mut y = from.y;
        while (x, y) != (to.x, to.y) {
            let sx = x + perp_dx;
            let sy = y + perp_dy;
            if *map.get(sx, sy).unwrap() == '.' {
                seed = Some((sx, sy));
                break 'outer;
            }
            x += dx;
            y += dy;
        }
    }
    
    // Flood fill from the seed point
    if let Some((seed_x, seed_y)) = seed {
        let mut stack = vec![(seed_x, seed_y)];
        while let Some((x, y)) = stack.pop() {
            if *map.get(x, y).unwrap() == '.' {
                map.set(x, y, 'X');
                stack.push((x + 1, y));
                stack.push((x - 1, y));
                stack.push((x, y + 1));
                stack.push((x, y - 1));
            }
        }
    }
    
    // map.print();
    
    // Cache areas for all point pairs
    let mut pairs: HashMap<UnorderedPointPair, i64> = HashMap::new();
    for p1 in &points {
        for p2 in &points {
            if p1 != p2 {
                let pair = UnorderedPointPair::new(*p1, *p2);
                if !pairs.contains_key(&pair) {
                    pairs.insert(pair, compute_area(p1, p2));
                }
            }
        }
    }
    
    // Find the largest rectangle where all cells are filled
    let max_area = pairs.iter()
        .filter(|(pair, _)| is_rectangle_filled(&map, &pair.0, &pair.1))
        .map(|(_, area)| *area)
        .max()
        .unwrap_or(0);
    
    Ok(max_area)
}

fn is_rectangle_filled(map: &VirtualMap<char>, p1: &Point, p2: &Point) -> bool {
    let min_x = p1.x.min(p2.x);
    let max_x = p1.x.max(p2.x);
    let min_y = p1.y.min(p2.y);
    let max_y = p1.y.max(p2.y);
    
    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let cell = *map.get(x, y).unwrap();
            if cell != 'X' && cell != '#' {
                return false;
            }
        }
    }
    true
}

fn fill_path(map: &mut VirtualMap<char>, from: Point, to: Point) {
    if from.x == to.x {
        // Vertical line
        let (min_y, max_y) = if from.y < to.y { (from.y, to.y) } else { (to.y, from.y) };
        for y in min_y..=max_y {
            map.set(from.x, y, 'X');
        }
    } else if from.y == to.y {
        // Horizontal line
        let (min_x, max_x) = if from.x < to.x { (from.x, to.x) } else { (to.x, from.x) };
        for x in min_x..=max_x {
            map.set(x, from.y, 'X');
        }
    }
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
        assert_eq!(r, 24);
        Ok(())
    }
}

