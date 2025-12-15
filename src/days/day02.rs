#![allow(dead_code)]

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
    let ranges = parse_input(input)?;
    let mut total_invalid_ids = 0;

    let mut digits = Vec::new();

    for range in ranges {
        for i in range.0..=range.1 {
            digits.clear();
            get_digits(i, &mut digits);
            let is_invalid = contains_duplicated_digits_sequence2(&digits, 2);
            if is_invalid {
                total_invalid_ids += i;
                //println!("Invalid ID: {}", i);
            }
        }
    }
    Ok(total_invalid_ids)
}


fn part2(input: &str) -> Result<u64> {
    let ranges = parse_input(input)?;
    let mut total_invalid_ids = 0;

    let mut digits = Vec::new();

    for range in ranges {
        for i in range.0..=range.1 {
            digits.clear();
            get_digits(i, &mut digits);
            let is_invalid = contains_duplicated_digits_sequence2_many(&digits);
            if is_invalid {
                total_invalid_ids += i;
                //println!("Invalid ID: {}", i);
            }
        }
    }
    Ok(total_invalid_ids)
}


// This is too thorough
fn contains_duplicated_digits_sequence(digits: &Vec<i32>) -> bool {
    for i in 0..digits.len() {
        let max_seq_length = (i + 1)/2;
        for seq_len in 1..=max_seq_length {
            let mut is_duplicated = true;
            for j in 0..seq_len {
                if digits[i - j] != digits[i - j - seq_len] {
                    is_duplicated = false;
                    break;
                }
            }
            if is_duplicated {
                return true;
            }
        }
    }
    false
}


fn contains_duplicated_digits_sequence2_many(digits: &Vec<u64>) -> bool {
    let mut mult = 2;
    while (digits.len() / mult) != 0 {
        if contains_duplicated_digits_sequence2(digits, mult) {
            return true;
        }
        mult += 1;
    }
    false
}



fn contains_duplicated_digits_sequence2(digits: &Vec<u64>, n: usize) -> bool {
    if digits.len() % n != 0 {
        return false;
    }
    let seq_length = digits.len()/n;
    for i in 0..seq_length {
        for j in 1..n {
            if digits[i] != digits[i + (j * seq_length)] {
                return false;
            }
        }
    }
    return true;
}

fn get_digits(i: u64, digits: &mut Vec<u64>) {
    let mut n = i;
    while n > 0 {
        digits.push(n % 10);
        n /= 10;
    }
    digits.reverse();
}


fn parse_input(input: &str) -> Result<Vec<(u64, u64)>> {
    let mut ranges = Vec::new();
    for line in input.split(',') {
        let (start, end) = line.split_once('-').unwrap();
        ranges.push((start.parse::<u64>()?, end.parse::<u64>()?));
    }
    Ok(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124";

    #[test]
    fn test_contains_duplicated_digits_sequence() -> Result<()>  {
        // Assuming contains_duplicated_digits_sequence takes an i32 as input

        // Cases without duplicated digits sequence
        assert_eq!(contains_duplicated_digits_sequence(&vec![1, 2, 3, 4]), false);

        // Cases with duplicated digits sequence at the start
        assert_eq!(contains_duplicated_digits_sequence(&vec![1, 1]), true); // double 1s
        assert_eq!(contains_duplicated_digits_sequence(&vec![1, 1, 2, 3]), true); // double 1s
        assert_eq!(contains_duplicated_digits_sequence(&vec![1, 2, 2, 3]), true); // double 2s
        assert_eq!(contains_duplicated_digits_sequence(&vec![1, 2, 3, 3]), true); // double 3s

        // Cases with repeating sequence
        assert_eq!(contains_duplicated_digits_sequence(&vec![1, 2, 1, 2]), true); // "12" repeats
        assert_eq!(contains_duplicated_digits_sequence(&vec![1, 2, 3, 1, 2, 3]), true); // "123" repeats

        // Edge cases: single digit
        assert_eq!(contains_duplicated_digits_sequence(&vec![5]), false);

        Ok(())
    }

    #[test]
    fn test_contains_duplicated_digits_sequence2() -> Result<()>  {
        assert_eq!(contains_duplicated_digits_sequence2(&vec![1, 2, 3, 4], 2), false);
        assert_eq!(contains_duplicated_digits_sequence2(&vec![1, 0, 0, 0], 2), false);

        assert_eq!(contains_duplicated_digits_sequence2(&vec![1, 2, 1, 2], 2), true);
        assert_eq!(contains_duplicated_digits_sequence2(&vec![1, 1], 2), true);
        Ok(())
    }

    
    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 1227775554);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 4174379265);
        Ok(())
    }
}

