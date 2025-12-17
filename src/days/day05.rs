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
    let (ranges, numbers): (Vec<(u64, u64)>, Vec<u64>) = parse_input(input)?;
    let mut fresh_counts = 0;
    for n in numbers {
        let is_fresh = ranges.iter().any(|(start, end)| *start <= n && n <= *end);
        if is_fresh {
            fresh_counts += 1;
        }
    }

    Ok(fresh_counts)
}

fn part2(input: &str) -> Result<u64> {
    let (ranges, _): (Vec<(u64, u64)>, Vec<u64>) = parse_input(input)?;
    let mut parts: Vec<(u64, u64)> = Vec::new();
    for (start, end) in ranges {
        // |-----------------|
        //     |-----|
        if parts
            .iter()
            .find(|(s, e)| *s <= start && *e >= end)
            .is_some()
        {
            // we are completely inside an existing range
            continue;
        }

        // |-----------------| |-----------------|
        //     |-----------------------------------------|

        //          |-----------------| |-----------------|
        // |-----------------------------------------|

        let mut new_start = start;
        if let Some((s, e)) = parts.iter().find(|(s, e)| *s <= start && *e >= start) {
            new_start = *s;
        }

        let mut new_end = end;
        if let Some((s, e)) = parts.iter().find(|(s, e)| *s <= end && *e >= end) {
            new_end = *e;
        }

        parts.retain_mut(|(s, e)| !(new_start <= *s && *e <= new_end));
        parts.push((new_start, new_end));
    }
    Ok(parts.iter().map(|(s, e)| e - s + 1).sum())
}

fn parse_input(input: &str) -> Result<(Vec<(u64, u64)>, Vec<u64>)> {
    let mut parts = input.trim().split("\n\n");
    let ranges_part = parts.next().expect("Missing ranges part");
    let numbers_part = parts.next().expect("Missing numbers part");

    let ranges = ranges_part
        .lines()
        .map(|line| {
            let (start, end) = line.split_once('-').expect("Invalid range format");
            Ok((start.parse()?, end.parse()?))
        })
        .collect::<Result<Vec<(u64, u64)>>>()?;

    let numbers = numbers_part
        .lines()
        .map(|line| Ok(line.parse()?))
        .collect::<Result<Vec<u64>>>()?;

    Ok((ranges, numbers))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
3-5
10-14
16-20
12-18

1
5
8
11
17
32
";

    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 3);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 14);
        Ok(())
    }
}
