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

use crate::utils::{CharMap, Map};

fn part1(input: &str) -> Result<u64> {
    let map = CharMap::new(input);
    let mut accessible_rolls = 0;
    for y in 0..map.height {
        for x in 0..map.width {
            if let Some('@') = map.get(x as i32, y as i32) {
                let surrounding_rolls = count_surrounding_rolls(&map, x as i32, y as i32)?;
                if surrounding_rolls < 4 {
                    accessible_rolls += 1;
                }
            }
        }
    }
    Ok(accessible_rolls)
}

fn count_surrounding_rolls(map: &impl Map, x: i32, y: i32) -> Result<u64> {
    let mut count = 0;
    for i in -1..=1 {
        for j in -1..=1 {
            if i == 0 && j == 0 {
                continue;
            }
            if let Some('@') = map.get(x + i, y + j) {
                count += 1;
            }
        }
    }
    Ok(count)
}

fn part2(input: &str) -> Result<u64> {
    let mut map = CharMap::new(input).to_mutable();
    let mut removed_rolls = 0;
    loop {
        let mut removed_roll = false;
        for y in 0..map.height {
            for x in 0..map.width {
                if let Some('@') = map.get(x as i32, y as i32) {
                    let surrounding_rolls = count_surrounding_rolls(&map, x as i32, y as i32)?;
                    if surrounding_rolls < 4 {
                        removed_rolls += 1;
                        map.set(x as i32, y as i32, '.');
                        removed_roll = true;
                    }
                }
            }
        }
        if !removed_roll {
            break;
        }
    }
    
    Ok(removed_rolls)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
..@@.@@@@.
@@@.@.@.@@
@@@@@.@.@@
@.@@@@..@.
@@.@@@@.@@
.@@@@@@@.@
.@.@.@.@@@
@.@@@.@@@@
.@@@@@@@@.
@.@.@@@.@.";

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 13);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 43);
        Ok(())
    }
}
