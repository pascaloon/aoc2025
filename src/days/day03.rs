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
fn part1(input: &str) -> Result<i32> {
    let banks = parse_input(input)?;
    let r = banks.iter().map(get_biggest_jolt).sum();
    Ok(r)
}

fn part2(input: &str) -> Result<i32> {
    let _banks = parse_input(input)?;
    Ok(0)
}

// fn get_biggest_jolt(bank: &Vec<i32>) -> i32 {
//     // find the biggest number, then the second biggest number that comes after it.
//     let (idx, biggest) = bank
//         .iter()
//         .enumerate()
//         .filter(|(n, _)| *n < bank.len() - 1)
//         .max_by_key(|(_, x)| *x)
//         .unwrap();
//     let (_, biggest_that_comes_after) = bank
//         .iter()
//         .enumerate()
//         .filter(|(i, _)| *i > idx)
//         .max_by_key(|(_, x)| *x)
//         .unwrap();
//     (biggest * 10) + biggest_that_comes_after
// }

fn get_biggest_jolt(bank: &Vec<i32>) -> i32 {
    let mut first = 0;
    let mut second = 0;
    for (i, v) in bank.iter().enumerate() {
        if *v > first && i < bank.len() - 1 {
            first = *v;
            second = 0;
        } else if *v > second {
            second = *v;
        }
    }
    (first * 10) + second
}

fn parse_input(input: &str) -> Result<Vec<Vec<i32>>> {
    let mut result = Vec::new();
    for line in input.lines() {
        result.push(
            line.chars()
                .map(|c| c.to_digit(10).unwrap() as i32)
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
        assert_eq!(r, 0);
        Ok(())
    }
}
