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

fn part2(input: &str) -> Result<u64> {
    let (nums, ops) = parse_input_v2(input)?;

    let mut grand_total = 0;
    for i in 0..ops.len() {
        match ops[i] {
            Op::Add => {
                let mut local_total = 0;
                for j in 0..nums[i].len() {
                    local_total += nums[i][j];
                }
                grand_total += local_total;
            }
            Op::Mul => {
                let mut local_total = 1;
                for j in 0..nums[i].len() {
                    local_total *= nums[i][j];
                }
                grand_total += local_total;
            }
        }
    }

    Ok(grand_total)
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

fn parse_input_v2(input: &str) -> Result<(Vec<Vec<u64>>, Vec<Op>)> {
    let mut lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    if lines.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }

    // Last line is ops
    let op_line = lines.pop().expect("Ops line missing");
    let ops: Vec<Op> = op_line
        .split_whitespace()
        .rev()
        .map(|token| match token {
            "*" => Ok(Op::Mul),
            "+" => Ok(Op::Add),
            _ => anyhow::bail!("Unknown op token: {}", token),
        })
        .collect::<Result<Vec<_>>>()?;

    let numbers_lines = lines;
    if numbers_lines.is_empty() {
        return Ok((Vec::new(), ops));
    }

    let max_len = numbers_lines.iter().map(|l| l.len()).max().unwrap_or(0);

    // Pad lines for easier indexing
    let padded_lines: Vec<Vec<char>> = numbers_lines
        .iter()
        .map(|l| format!("{:<width$}", l, width = max_len).chars().collect())
        .collect();

    let mut groups: Vec<Vec<u64>> = Vec::new();
    let mut current_group: Vec<u64> = Vec::new();

    for col in (0..max_len).rev() {
        let is_empty_col = padded_lines.iter().all(|line| line[col] == ' ');

        if is_empty_col {
            if !current_group.is_empty() {
                groups.push(current_group);
                current_group = Vec::new();
            }
        } else {
            let mut num_str = String::new();
            for line in &padded_lines {
                if line[col].is_ascii_digit() {
                    num_str.push(line[col]);
                }
            }
            if !num_str.is_empty() {
                current_group.push(num_str.parse()?);
            }
        }
    }
    if !current_group.is_empty() {
        groups.push(current_group);
    }

    Ok((groups, ops))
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
    fn test_parse_v2() -> Result<()> {
        let (nums, ops) = parse_input_v2(TEST_INPUT)?;

        assert_eq!(nums.len(), 4);

        assert_eq!(nums[0].len(), 3);
        assert_eq!(nums[1].len(), 3);
        assert_eq!(nums[2].len(), 3);
        assert_eq!(nums[3].len(), 3);

        assert_eq!(nums[0], vec![4, 431, 623]);
        assert_eq!(nums[1], vec![175, 581, 32]);
        assert_eq!(nums[2], vec![8, 248, 369]);
        assert_eq!(nums[3], vec![356, 24, 1]);

        assert_eq!(ops.len(), 4);
        assert_eq!(ops[0], Op::Add);
        assert_eq!(ops[1], Op::Mul);
        assert_eq!(ops[2], Op::Add);
        assert_eq!(ops[3], Op::Mul);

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
        assert_eq!(r, 3263827);
        Ok(())
    }
}
