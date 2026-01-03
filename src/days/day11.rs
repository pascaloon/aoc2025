#![allow(dead_code)]


use std::collections::{HashMap};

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

fn part1(_input: &str) -> Result<u64> {
    let connections = parse_input(_input)?;
    let all_paths = find_all_paths(&connections, "you", "out");
    Ok(all_paths.len() as u64)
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

const MANDATORY_NODES: [&'static str; 2] = ["dac", "fft"];
const START_NODE: &'static str = "svr";
const END_NODE: &'static str = "out";

fn part2(_input: &str) -> Result<u64> {


    let connections = parse_input(_input)?;

    // node -> bitmask of mandatory nodes contained for the path of that node until the end node.
    let mut cache: HashMap<&str, CachedItem> = HashMap::new();

    let first = CurrentItem { node: START_NODE };

    println!("filling cache...");
    fill_cache(&connections, first, &mut cache);

    println!("counting paths...");
    let mut cache2: HashMap<CurrentItem2, u64> = HashMap::new();
    let r = count_valid_paths(&connections, CurrentItem2 {node: START_NODE, accumenlated_mandatory_nodes: 0}, &cache, &mut cache2);
    Ok(r)
}

fn count_valid_paths<'a>(connections: &HashMap<&'a str, Vec<&'a str>>, item: CurrentItem2<'a>, cache: &HashMap<&'a str, CachedItem>, count_cache: &mut HashMap<CurrentItem2<'a>, u64>) -> u64 {
    if item.node == END_NODE {
        // println!("end");
        return 1;
    }

    if let Some(&count) = count_cache.get(&item) {
        return count;
    }

    let mandatory_nodes_in_subpaths = cache.get(item.node).unwrap().mandatory_nodes_in_subpaths;
    let combined_mandatory_nodes = mandatory_nodes_in_subpaths | item.accumenlated_mandatory_nodes;
    if !is_path_valid(combined_mandatory_nodes) {
        return 0;
    }

    let accumenlated_mandatory_nodes = compute_current_node_mask(item.node) | item.accumenlated_mandatory_nodes;

    let mut valid_paths_count = 0;
    for &connection in connections.get(item.node).unwrap() {
        valid_paths_count += count_valid_paths(connections, CurrentItem2 {node: connection, accumenlated_mandatory_nodes}, cache, count_cache);
    }
    count_cache.insert(item, valid_paths_count);
    valid_paths_count
}

fn fill_cache<'a>(connections: &HashMap<&'a str, Vec<&'a str>>, item: CurrentItem<'a>, cache: &mut HashMap<&'a str, CachedItem>) -> u32 {
    // println!("{} - {}", item.node, item.mandatory_nodes_visited);

    if item.node == END_NODE {
        // end reached
        return 0;
    }

    match cache.get(item.node) {
        Some(CachedItem { mandatory_nodes_in_subpaths: mask }) => {
            // Can reach the end and contains
            *mask
        },
        None => {
            // Not cached
            let mut mandatory_nodes_in_subpaths = compute_current_node_mask(item.node);
            for &connection in connections.get(item.node).unwrap() {
                let child_mask = fill_cache(connections, CurrentItem { node: connection }, cache);
                mandatory_nodes_in_subpaths |= child_mask;
            }

            cache.insert(item.node, CachedItem { mandatory_nodes_in_subpaths });
            mandatory_nodes_in_subpaths
        }
    }
}

fn compute_current_node_mask(node: &str) -> u32 {
    let mut mask_for_node = 0;
    for (i, &mandatory_node) in MANDATORY_NODES.iter().enumerate()  {
        let v = (node == mandatory_node) as u32;
        mask_for_node |= v << i;
    }

    mask_for_node
}

fn is_path_valid(mask: u32) -> bool {
    let mandatory_nodes_visited_count = mask.count_ones();
    mandatory_nodes_visited_count as usize == MANDATORY_NODES.len()
}

struct CurrentItem<'a> {
    node: &'a str
}

#[derive(Eq, PartialEq, Hash)]
struct CurrentItem2<'a> {
    node: &'a str,
    accumenlated_mandatory_nodes: u32
}

struct CachedItem {
    mandatory_nodes_in_subpaths: u32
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

