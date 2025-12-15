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

// Failed tries: 464
fn part1(input: &str) -> Result<i32> {
    let mut x = 50;
    let mut times_zero = 0;
    for line in input.lines() {
        let direction = &line[0..1];
        let steps = &line[1..].parse::<i32>().unwrap();
        let dir = match direction {
            "L" => -1,
            "R" => 1,
            _ => anyhow::bail!("Invalid direction: {}", direction),
        };
        x += dir * steps;
        x = x % 100;
        if x < 0 {
            x = 100 + x;
        }
        if x == 0 {
            times_zero += 1;
        }

        println!("{} {} {} => {}", line, dir, steps, x);
    }
    Ok(times_zero)
}

fn part2(_input: &str) -> Result<i32> {
    println!("Day 01 Part 2: Not implemented");
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
L68
L30
R48
L5
R60
L55
L1
L99
R14
L82";

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 3);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 0);
        Ok(())
    }
}
