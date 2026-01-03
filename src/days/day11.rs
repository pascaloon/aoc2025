#![allow(dead_code)]


use std::collections::HashMap;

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

fn part1(_input: &str) -> Result<i64> {
    let connections = parse_input(_input)?;
    let all_paths = find_all_paths(&connections, "you", "out");
    Ok(all_paths.len() as i64)
}

fn part2(_input: &str) -> Result<i64> {
    let connections = parse_input(_input)?;
    let all_paths = find_all_paths(&connections, "svr", "out");
    let r = all_paths.iter().filter(|path| path.contains(&"dac") && path.contains(&"fft")).count();
    Ok(r as i64)

}


fn find_all_paths<'a>(
    connections: &HashMap<&'a str, Vec<&'a str>>,
    start: &'a str,
    end: &'a str,
) -> Vec<Vec<&'a str>> {
    use std::collections::VecDeque;

    let mut all_paths: Vec<Vec<&str>> = Vec::new();
    let mut queue = VecDeque::new();
    queue.push_back((start, vec![start]));

    while let Some((node, path)) = queue.pop_front() {
        if node == end {
            all_paths.push(path.clone());
            continue;
        }
        if let Some(children) = connections.get(node) {
            for &child in children {
                if !path.contains(&child) {
                    let mut new_path = path.clone();
                    new_path.push(child);
                    queue.push_back((child, new_path));
                }
            }
        }
    }

    all_paths
}


fn parse_input(input: &str) -> Result<HashMap<&str, Vec<&str>>> {
    let mut map = HashMap::new();
    for line in input.lines() {
        let (key, value) = line.split_once(':').unwrap();
        map.insert(key, value.split_whitespace().collect());
    }
    Ok(map)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT_1: &str = "\
aaa: you hhh
you: bbb ccc
bbb: ddd eee
ccc: ddd eee fff
ddd: ggg
eee: out
fff: out
ggg: out
hhh: ccc fff iii
iii: out";

    #[test]
    fn test_parse_input() -> Result<()> {
        let parsed = parse_input(TEST_INPUT_1)?;
        assert_eq!(parsed.get("aaa"), Some(&vec!["you", "hhh"]));
        assert_eq!(parsed.get("you"), Some(&vec!["bbb", "ccc"]));
        assert_eq!(parsed.get("bbb"), Some(&vec!["ddd", "eee"]));
        assert_eq!(parsed.get("ccc"), Some(&vec!["ddd", "eee", "fff"]));
        assert_eq!(parsed.get("ddd"), Some(&vec!["ggg"]));
        assert_eq!(parsed.get("eee"), Some(&vec!["out"]));
        assert_eq!(parsed.get("fff"), Some(&vec!["out"]));
        assert_eq!(parsed.get("ggg"), Some(&vec!["out"]));
        assert_eq!(parsed.get("hhh"), Some(&vec!["ccc", "fff", "iii"]));
        assert_eq!(parsed.get("iii"), Some(&vec!["out"]));
        Ok(())
    }


    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT_1)?;
        assert_eq!(r, 5);
        Ok(())
    }

const TEST_INPUT_2: &str = "\
svr: aaa bbb
aaa: fft
fft: ccc
bbb: tty
tty: ccc
ccc: ddd eee
ddd: hub
hub: fff
eee: dac
dac: fff
fff: ggg hhh
ggg: out
hhh: out";

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT_2)?;
        assert_eq!(r, 2);
        Ok(())
    }
}

