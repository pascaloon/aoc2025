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

    // djkstra traversal of the tree. collect all the paths from "you" to "out"
    use std::collections::VecDeque;

    // Store: all paths found from "you" to "out"
    let mut all_paths: Vec<Vec<&str>> = Vec::new();

    // Each entry is (current_node, [path-so-far])
    let mut queue = VecDeque::new();
    queue.push_back(("you", vec!["you"]));

    while let Some((node, path)) = queue.pop_front() {
        if node == "out" {
            all_paths.push(path.clone());
            continue;
        }
        if let Some(children) = connections.get(node) {
            for &child in children {
                // Don't revisit nodes in the current path (prevents cycles)
                if !path.contains(&child) {
                    let mut new_path = path.clone();
                    new_path.push(child);
                    queue.push_back((child, new_path));
                }
            }
        }
    }
    Ok(all_paths.len() as i64)
}

fn part2(_input: &str) -> Result<i64> {
    Ok(0)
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

    const TEST_INPUT: &str = "\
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
        let parsed = parse_input(TEST_INPUT)?;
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
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 5);
        Ok(())
    }

    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 0);
        Ok(())
    }
}

