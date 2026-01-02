use std::collections::{HashMap, HashSet};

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

fn part2(input: &str) -> Result<i64> {
    let points = parse_input(input)?;
    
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
                visited.insert(*p);
                current = *p;
            }
            None => {
                segments.push((current, start));
                break;
            }
        }
    }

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
    
    // Sort by area descending, find first rectangle with no segments cutting through
    let mut pairs: Vec<_> = pairs.into_iter().collect();
    pairs.sort_by_key(|(_, area)| std::cmp::Reverse(*area));
    
    let max_area = pairs.iter()
        .filter(|(pair, _)| !has_segment_cutting_through(&segments, &pair.0, &pair.1))
        .map(|(_, area)| *area)
        .next()
        .unwrap_or(0);
    
    Ok(max_area)
}

fn has_segment_cutting_through(segments: &[(Point, Point)], p1: &Point, p2: &Point) -> bool {
    let min_x = p1.x.min(p2.x);
    let max_x = p1.x.max(p2.x);
    let min_y = p1.y.min(p2.y);
    let max_y = p1.y.max(p2.y);
    
    for (seg_start, seg_end) in segments {
        if seg_start.x == seg_end.x {
            // Vertical segment
            let seg_x = seg_start.x;
            let seg_min_y = seg_start.y.min(seg_end.y);
            let seg_max_y = seg_start.y.max(seg_end.y);
            
            // Check if segment x is strictly inside rectangle x range
            if seg_x > min_x && seg_x < max_x {
                // Check if segment y range overlaps with rectangle y range
                if seg_min_y < max_y && seg_max_y > min_y {
                    return true;
                }
            }
        } else if seg_start.y == seg_end.y {
            // Horizontal segment
            let seg_y = seg_start.y;
            let seg_min_x = seg_start.x.min(seg_end.x);
            let seg_max_x = seg_start.x.max(seg_end.x);
            
            // Check if segment y is strictly inside rectangle y range
            if seg_y > min_y && seg_y < max_y {
                // Check if segment x range overlaps with rectangle x range
                if seg_min_x < max_x && seg_max_x > min_x {
                    return true;
                }
            }
        }
    }
    false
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

