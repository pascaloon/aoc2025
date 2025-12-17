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

fn part1(input: &str) -> Result<u64> {
    let (nums, ops) = parse_input(input)?;
    let size = nums[0].len();

    let mut grand_total = 0;
    for i in 0..size {
        match ops[i] {
            Op::Add => {
                let mut local_total = 0;
                for j in 0..nums.len() {
                    local_total += nums[j][i];
                }
                grand_total += local_total;
            }
            Op::Mul => {
                let mut local_total = 1;
                for j in 0..nums.len() {
                    local_total *= nums[j][i];
                }
                grand_total += local_total;
            }
        }
    }

    Ok(grand_total)
}

fn part2(_input: &str) -> Result<u64> {
    Ok(0)
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Op {
    Add,
    Mul,
}

fn parse_input(input: &str) -> Result<(Vec<Vec<u64>>, Vec<Op>)> {
    let mut numbers = Vec::new();
    let mut ops = Vec::new();

    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        let mut current_line_numbers = Vec::new();
        for token in line.split_whitespace() {
            if let Ok(num) = token.parse::<u64>() {
                current_line_numbers.push(num);
            } else {
                match token {
                    "*" => ops.push(Op::Mul),
                    "+" => ops.push(Op::Add),
                    _ => anyhow::bail!("Unknown token: {}", token),
                }
            }
        }
        if !current_line_numbers.is_empty() {
            numbers.push(current_line_numbers);
        }
    }
    Ok((numbers, ops))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
123 328  51 64 
 45 64  387 23 
  6 98  215 314
*   +   *   +  ";

    #[test]
    fn test_parse() -> Result<()> {
        let (nums, ops) = parse_input(TEST_INPUT)?;
        assert_eq!(nums.len(), 3);
        assert_eq!(nums[0], vec![123, 328, 51, 64]);
        assert_eq!(ops.len(), 4);
        assert_eq!(ops[0], Op::Mul);
        assert_eq!(ops[1], Op::Add);
        Ok(())
    }

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 4277556);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 0);
        Ok(())
    }
}
