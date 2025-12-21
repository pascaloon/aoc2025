use std::collections::HashMap;

use anyhow::Result;


pub fn run(input: &str, part: u8) -> Result<()> {
    let r = match part {
        1 => part1(input, 1000),
        2 => part2(input),
        _ => anyhow::bail!("Invalid part: {}", part),
    };
    println!("{}", r?);
    Ok(())
}

fn part1(input: &str, max_count: usize) -> Result<u64> {
    let points = parse_input(input)?;
    let pairs = get_ordered_distances(points);

    let mut circuits: Vec<Vec<Point>>  = Vec::new();
    let mut i = 0;
    for (pair, _) in pairs {
        // if circuits.len() >= max_count {
        //     break;
        // }
        if i >= max_count {
            break;
        }
        
        let circuit_a = circuits.iter().enumerate().find(|(_, circuit)| circuit.contains(&pair.0)).map(|(i, _)| i);
        let circuit_b = circuits.iter().enumerate().find(|(_, circuit)| circuit.contains(&pair.1)).map(|(i, _)| i);
        i += 1;
        
        match (circuit_a, circuit_b) {
            (Some(circuit_a), Some(circuit_b)) if circuit_a == circuit_b => {
                continue;
            }
            (Some(circuit_a), Some(circuit_b)) => {
                let vec_b = circuits[circuit_b].clone();
                circuits[circuit_a].extend(vec_b);
                circuits.remove(circuit_b);
            }
            (Some(circuit_a), None) => {
                circuits[circuit_a].push(pair.1);
            }
            (None, Some(circuit_b)) => {
                circuits[circuit_b].push(pair.0);
            }
            (None, None) => {
                circuits.push(vec![pair.0, pair.1]);
            }
        }

    }
    circuits.sort_by_key(|circuit| usize::max_value() - circuit.len());
    let r = circuits.iter().take(3).map(|circuit| circuit.len() as u64).fold(1, |acc, x| acc * x);
    Ok(r)
}


fn part2(input: &str) -> Result<u64> {
    let points = parse_input(input)?;
    let pairs = get_ordered_distances(points);

    let mut circuits: Vec<Vec<Point>>  = Vec::new();
    let mut last_connected_pair = None;

    for (pair, _) in pairs {
        // if circuits.len() >= max_count {
        //     break;
        // }
        // if i >= max_count {
        //     break;
        // }
        
        let circuit_a = circuits.iter().enumerate().find(|(_, circuit)| circuit.contains(&pair.0)).map(|(i, _)| i);
        let circuit_b = circuits.iter().enumerate().find(|(_, circuit)| circuit.contains(&pair.1)).map(|(i, _)| i);

        
        match (circuit_a, circuit_b) {
            (Some(circuit_a), Some(circuit_b)) if circuit_a == circuit_b => {
                continue;
            }
            (Some(circuit_a), Some(circuit_b)) => {
                let vec_b = circuits[circuit_b].clone();
                circuits[circuit_a].extend(vec_b);
                circuits.remove(circuit_b);
                last_connected_pair = Some((pair.0, pair.1));
            }
            (Some(circuit_a), None) => {
                circuits[circuit_a].push(pair.1);
                last_connected_pair = Some((pair.0, pair.1));
            }
            (None, Some(circuit_b)) => {
                circuits[circuit_b].push(pair.0);
                last_connected_pair = Some((pair.0, pair.1));
            }
            (None, None) => {
                circuits.push(vec![pair.0, pair.1]);
            }
        }

    }
    let (p1, p2) = last_connected_pair.unwrap();
    let r = p1.x * p2.x;
    Ok(r as u64)
}



fn get_ordered_distances(points: Vec<Point>) -> Vec<(UnorderedPointPair, i64)> {
    let mut pairs: HashMap<UnorderedPointPair, i64> = HashMap::new();
    for p1 in points.iter() {
        for p2 in points.iter() {
            let pair = UnorderedPointPair::new(*p1, *p2);
            if p1 != p2 && !pairs.contains_key(&pair) {
                let distance = compute_distance_squared(p1, p2);
                pairs.insert(pair, distance);
            }
        }
    }

    let mut pairs = pairs.into_iter().collect::<Vec<_>>();
    pairs.sort_by_key(|(_, distance)| *distance);
    pairs
}

fn compute_distance_squared(p1: &Point, p2: &Point) -> i64 {
    (p1.x - p2.x).pow(2) + (p1.y - p2.y).pow(2) + (p1.z - p2.z).pow(2)
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Point {
    x: i64,
    y: i64,
    z: i64,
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

fn parse_input(input: &str) -> Result<Vec<Point>> {
    input
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let mut parts = line.split(',');
            let x = parts.next().ok_or_else(|| anyhow::anyhow!("Missing x in line: {}", line))?.trim().parse()?;
            let y = parts.next().ok_or_else(|| anyhow::anyhow!("Missing y in line: {}", line))?.trim().parse()?;
            let z = parts.next().ok_or_else(|| anyhow::anyhow!("Missing z in line: {}", line))?.trim().parse()?;
            Ok(Point { x, y, z })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
162,817,812
57,618,57
906,360,560
592,479,940
352,342,300
466,668,158
542,29,236
431,825,988
739,650,466
52,470,668
216,146,977
819,987,18
117,168,530
805,96,715
346,949,466
970,615,88
941,993,340
862,61,35
984,92,344
425,690,689";

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT, 10)?;
        assert_eq!(r, 40);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 25272);
        Ok(())
    }
}

