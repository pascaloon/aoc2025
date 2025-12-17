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

// failed tries: 16888
fn part1(input: &str) -> Result<u64> {
    let banks = parse_input(input)?;
    let r = banks.iter().map(|bank| get_biggest_jolt(bank, 2)).sum();
    Ok(r)
}

// failed tries: 3951327757
fn part2(input: &str) -> Result<u64> {
    let banks = parse_input(input)?;
    let r = banks.iter().map(|bank| get_biggest_jolt(bank, 12)).sum();
    Ok(r)
}

fn get_biggest_jolt(bank: &Vec<u64>, count: usize) -> u64 {
    let mut numbers = vec![0; count];
    for (i, v) in bank.iter().enumerate() {
        let remaining_batteries = bank.len() - i;
        for (j, n) in numbers.iter_mut().enumerate() {
            if *v > *n && remaining_batteries >= count - j {
                *n = *v;
                reset_to_zero(&mut numbers, j + 1);
                break;
            }
        }
    }

    let mut r = 0;
    for n in numbers.iter() {
        r = r * 10 + n;
    }
    // println!("{}", r);
    r
}

fn reset_to_zero(numbers: &mut Vec<u64>, index: usize) {
    for i in index..numbers.len() {
        numbers[i] = 0;
    }
}

fn parse_input(input: &str) -> Result<Vec<Vec<u64>>> {
    let mut result = Vec::new();
    for line in input.lines() {
        result.push(
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as u64)
                .collect(),
        );
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "987654321111111
811111111111119
234234234234278
818181911112111";

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 357);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 3121910778619);
        Ok(())
    }
}
