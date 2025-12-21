use std::collections::HashMap;

use anyhow::Result;

use crate::utils::CharMap;

pub fn run(input: &str, part: u8) -> Result<()> {
    let r = match part {
        1 => part1(input),
        2 => part2(input),
        _ => anyhow::bail!("Invalid part: {}", part),
    };
    println!("{}", r?);
    Ok(())
}

fn part1(_input: &str) -> Result<u64> {
    let mut map = CharMap::new(_input).to_mutable();
    let (ox, mut y) = map.find('S').unwrap();
    map.set(ox, y, '|');

    let mut count = 0;
    while (y as usize) < (map.height-1) {
        for x in 0..map.width {
            if map.get(x as i32, y as i32) == Some('|') {
                if map.get(x as i32, y as i32 + 1) == Some('.') {
                    map.set(x as i32, y as i32 + 1, '|');
                } else if map.get(x as i32, y as i32 + 1) == Some('^') {
                    map.set(x as i32 - 1, y as i32 + 1, '|');
                    map.set(x as i32 + 1, y as i32 + 1, '|');
                    count += 1;
                }
            }
        }
        y += 1;
    }

    Ok(count)
}

// 3186 too low
// 752927414 too low
// 10029501563574 is too low
fn part2(_input: &str) -> Result<u64> {
    let map = CharMap::new(_input);
    let mut cache = HashMap::new();

    
    let (x, y) = map.find('S').unwrap();
    let count = count_splits(x, y+1, &map, &mut cache);

    Ok(count)
}

fn count_splits(x: i32, y: i32, map: &CharMap, cache: &mut HashMap<(i32, i32), u64>) -> u64 {
    if y == (map.height as i32 - 1) {
        return 1;
    } else if let Some(&count) = cache.get(&(x, y)) {
        return count;
    }

    let below = map.get(x, y + 1);
    let count = match below {
        Some('.') => count_splits(x, y + 1, map, cache),
        Some('^') => count_splits(x - 1, y + 1, map, cache) + count_splits(x + 1, y + 1, map, cache),
        other => panic!("Invalid character below at ({}, {}): {:?}", x, y + 1, other),
    };

    cache.insert((x, y), count);
    count
}


#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
.......S.......
...............
.......^.......
...............
......^.^......
...............
.....^.^.^.....
...............
....^.^...^....
...............
...^.^...^.^...
...............
..^...^.....^..
...............
.^.^.^.^.^...^.
...............";

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 21);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 40);
        Ok(())
    }
}

