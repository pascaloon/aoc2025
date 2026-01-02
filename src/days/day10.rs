#![allow(dead_code)]


use anyhow::{Context, Result};
use std::collections::{BinaryHeap, HashSet};
use std::cmp::Reverse;

pub fn run(input: &str, part: u8) -> Result<()> {
    let r = match part {
        1 => part1(input),
        2 => part2(input),
        _ => anyhow::bail!("Invalid part: {}", part),
    };
    println!("{}", r?);
    Ok(())
}

fn part1(input: &str) -> Result<i64> {
    let machines = parse(input)?;
    let mut total_least_amount_of_button_presses: u64 = 0;
    for machine in machines.iter() {
        total_least_amount_of_button_presses += compute_least_amount_of_button_presses(machine);
    }
    Ok(total_least_amount_of_button_presses as i64)
}



fn compute_least_amount_of_button_presses(machine: &Machine) -> u64 {
    let start_state: u64 = 0;
    
    // Check if start is already the goal
    if start_state == machine.target_lights_state {
        return 0;
    }
    
    // For admissible heuristic: max bits any button can toggle
    let max_bits_per_button = machine.buttons.iter()
        .map(|b| b.0.count_ones())
        .max()
        .unwrap_or(1) as u64;
    
    // Priority queue: Reverse((priority, state, cost)) for min-heap behavior
    // priority = cost + heuristic (A* f = g + h)
    // Heuristic: ceil(hamming_distance / max_bits_per_button) - admissible
    let mut queue: BinaryHeap<Reverse<(u64, u64, u64)>> = BinaryHeap::new();
    let mut visited: HashSet<u64> = HashSet::new();
    
    visited.insert(start_state);
    
    for btn in machine.buttons.iter() {
        let new_state = start_state ^ btn.0;
        let cost = 1u64; // First button press
        let hamming = (new_state ^ machine.target_lights_state).count_ones() as u64;
        let heuristic = (hamming + max_bits_per_button - 1) / max_bits_per_button;
        let priority = cost + heuristic; // A* f = g + h
        queue.push(Reverse((priority, new_state, cost)));
    }

    while let Some(Reverse((_, current_state, cost))) = queue.pop() {
        if !visited.insert(current_state) {
            continue; // Already visited with lower or equal cost
        }
        
        if current_state == machine.target_lights_state {
            return cost;
        }
        
        for btn in machine.buttons.iter() {
            let new_state = current_state ^ btn.0;
            if !visited.contains(&new_state) {
                let new_cost = cost + 1;
                let hamming = (new_state ^ machine.target_lights_state).count_ones() as u64;
                let heuristic = (hamming + max_bits_per_button - 1) / max_bits_per_button;
                let priority = new_cost + heuristic;
                queue.push(Reverse((priority, new_state, new_cost)));
            }
        }
    }
    unreachable!("No solution found")
}


fn part2(input: &str) -> Result<i64> {
    let machines = parse(input)?;

    let max_jolts_count = machines.iter().map(|m| m.num_jolts).max().unwrap();
    let max_jolt_val = machines.iter()
        .map(|m| (0..m.num_jolts).map(|i| get_jolt(m.jolts, i)).max().unwrap())
        .max().unwrap();
    println!("max_jolts_count: {}, max_jolt_val: {}", max_jolts_count, max_jolt_val);
    
    let mut total_least_amount_of_button_presses: u64 = 0;
    let mut i = 0;
    for machine in machines.iter() {
        println!("Machine: {}...", i);
        println!("Machine: {:?}", machine);
        i += 1;
        total_least_amount_of_button_presses += compute_least_amount_of_button_presses_for_jolts(machine);
    }
    Ok(total_least_amount_of_button_presses as i64)
}

fn compute_least_amount_of_button_presses_for_jolts(machine: &Machine) -> u64 {
    let num_jolts = machine.num_jolts;
    let start_state: u128 = 0;
    let target_state = machine.jolts;
    
    // Check if start is already the goal
    if start_state == target_state {
        return 0;
    }
    
    // For admissible heuristic: max indices any button can affect
    let max_indices_per_button = machine.buttons.iter()
        .map(|b| b.0.count_ones())
        .max()
        .unwrap_or(1) as i32;
    
    // Priority queue: (priority, state, cost) with Reverse for min-heap
    let mut queue: BinaryHeap<Reverse<(i64, u128, u64)>> = BinaryHeap::new();
    let mut visited: HashSet<u128> = HashSet::new();
    
    visited.insert(start_state);
    
    // Helper to apply a button: increment counters at button's indices
    let apply_button = |state: u128, btn: &Button| -> u128 {
        let mut new_state = state;
        for i in 0..num_jolts {
            if (btn.0 >> i) & 1 == 1 {
                let shift = i as u32 * BITS_PER_JOLT;
                let current = (new_state >> shift) & JOLT_MASK;
                new_state = (new_state & !(JOLT_MASK << shift)) | ((current + 1) << shift);
            }
        }
        new_state
    };
    
    // Helper to compute heuristic: ceil(remaining_increments / max_indices_per_button)
    let heuristic = |state: u128| -> i64 {
        let mut remaining: i32 = 0;
        for i in 0..num_jolts {
            remaining += get_jolt(target_state, i) - get_jolt(state, i);
        }
        ((remaining + max_indices_per_button - 1) / max_indices_per_button) as i64
    };
    
    // Initialize queue with first button presses
    for btn in machine.buttons.iter() {
        let new_state = apply_button(start_state, btn);
        let cost = 1u64;
        let priority = cost as i64 + heuristic(new_state);
        queue.push(Reverse((priority, new_state, cost)));
    }

    while let Some(Reverse((_, current_state, cost))) = queue.pop() {
        if !visited.insert(current_state) {
            continue; // Already visited
        }
        
        if current_state == target_state {
            return cost;
        }
        
        //println!("[{}] Current state: {:?}", cost, current_state);

        for btn in machine.buttons.iter() {
            let new_state = apply_button(current_state, btn);
            
            // Prune: skip if any counter exceeds target (can't decrease)
            let valid = (0..num_jolts).all(|i| get_jolt(new_state, i) <= get_jolt(target_state, i));
            
            if valid && !visited.contains(&new_state) {
                let new_cost = cost + 1;
                let priority = new_cost as i64 + heuristic(new_state);
                queue.push(Reverse((priority, new_state, new_cost)));
            }
        }
    }
    unreachable!("No solution found")
}

const BITS_PER_JOLT: u32 = 10;
const JOLT_MASK: u128 = (1 << BITS_PER_JOLT) - 1; // 0x3FF

#[inline]
fn get_jolt(packed: u128, index: usize) -> i32 {
    ((packed >> (index as u32 * BITS_PER_JOLT)) & JOLT_MASK) as i32
}

#[inline]
fn pack_jolts(jolts: &[i32]) -> u128 {
    let mut packed = 0u128;
    for (i, &jolt) in jolts.iter().enumerate() {
        packed |= (jolt as u128 & JOLT_MASK) << (i as u32 * BITS_PER_JOLT);
    }
    packed
}

#[derive(Debug, Clone, Copy)]
struct Button(u64);

#[derive(Debug, Clone)]
struct Machine {
    target_lights_state: u64,
    buttons: Vec<Button>,
    jolts: u128,
    num_jolts: usize,
}


fn parse(input: &str) -> Result<Vec<Machine>> {
    input.lines().map(parse_machine).collect()
}

fn parse_machine(line: &str) -> Result<Machine> {
    // Parse target_lights_state from [...] as bitmask
    let lights_start = line.find('[').context("Missing '['")?;
    let lights_end = line.find(']').context("Missing ']'")?;
    let lights_str = &line[lights_start + 1..lights_end];
    let mut target_lights_state: u64 = 0;
    for (i, c) in lights_str.chars().enumerate() {
        if c == '#' {
            target_lights_state |= 1 << i;
        }
    }

    // Parse jolts from {...}
    let jolts_start = line.find('{').context("Missing '{'")?;
    let jolts_end = line.find('}').context("Missing '}'")?;
    let jolts_str = &line[jolts_start + 1..jolts_end];
    let jolts: Vec<i32> = jolts_str
        .split(',')
        .map(|s| s.trim().parse::<i32>())
        .collect::<Result<_, _>>()
        .context("Failed to parse jolts")?;

    // Parse buttons from (...) - everything between ] and {
    let buttons_section = &line[lights_end + 1..jolts_start];
    let mut buttons = Vec::new();
    let mut in_parens = false;
    let mut current_button = String::new();

    for c in buttons_section.chars() {
        match c {
            '(' => {
                in_parens = true;
                current_button.clear();
            }
            ')' => {
                in_parens = false;
                let mut button_mask: u64 = 0;
                for s in current_button.split(',') {
                    let index: usize = s.trim().parse()
                        .context("Failed to parse button index")?;
                    button_mask |= 1 << index;
                }
                buttons.push(Button(button_mask));
            }
            _ if in_parens => current_button.push(c),
            _ => {}
        }
    }

    let num_jolts = jolts.len();
    Ok(Machine {
        target_lights_state,
        buttons,
        jolts: pack_jolts(&jolts),
        num_jolts,
    })
}


#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = "\
[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}
[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}
[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}";

    #[test]
    fn test_pack_jolts_roundtrip() {
        // Test that pack_jolts and get_jolt are inverses
        let original = [3, 5, 4, 7];
        let packed = pack_jolts(&original);
        for (i, &expected) in original.iter().enumerate() {
            assert_eq!(get_jolt(packed, i), expected, "Mismatch at index {}", i);
        }

        // Test with more values (up to 10 jolts, max value 1023)
        let original2 = [0, 1, 512, 1023, 100, 255, 999, 42, 7, 333];
        let packed2 = pack_jolts(&original2);
        for (i, &expected) in original2.iter().enumerate() {
            assert_eq!(get_jolt(packed2, i), expected, "Mismatch at index {}", i);
        }

        // Test edge case: empty
        let empty: [i32; 0] = [];
        let packed_empty = pack_jolts(&empty);
        assert_eq!(packed_empty, 0);

        // Test single value
        let single = [42];
        let packed_single = pack_jolts(&single);
        assert_eq!(get_jolt(packed_single, 0), 42);
    }

    #[test]
    fn test_parse_machine1() -> Result<()> {
        let machine = parse_machine("[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}")?;
        // [.##.] -> bits 1 and 2 set -> 0b0110 = 6
        assert_eq!(machine.target_lights_state, 0b0110);
        assert_eq!(machine.buttons.len(), 6);
        assert_eq!(machine.buttons[0].0, 1 << 3);           // (3) -> bit 3
        assert_eq!(machine.buttons[1].0, (1 << 1) | (1 << 3)); // (1,3) -> bits 1,3
        assert_eq!(machine.buttons[2].0, 1 << 2);           // (2) -> bit 2
        assert_eq!(machine.buttons[3].0, (1 << 2) | (1 << 3)); // (2,3) -> bits 2,3
        assert_eq!(machine.buttons[4].0, (1 << 0) | (1 << 2)); // (0,2) -> bits 0,2
        assert_eq!(machine.buttons[5].0, (1 << 0) | (1 << 1)); // (0,1) -> bits 0,1
        assert_eq!(machine.num_jolts, 4);
        assert_eq!(machine.jolts, pack_jolts(&[3, 5, 4, 7]));
        Ok(())
    }

    #[test]
    fn test_part1_machine1() -> Result<()> {
        let r = part1("[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}")?;
        assert_eq!(r, 2);
        Ok(())
    }

    #[test]
    fn test_part1_machine2() -> Result<()> {
        let r = part1("[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}")?;
        assert_eq!(r, 3);
        Ok(())
    }

    #[test]
    fn test_part1_machine3() -> Result<()> {
        let r = part1("[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}")?;
        assert_eq!(r, 2);
        Ok(())
    }


    #[test]
    fn test_part1() -> Result<()> {
        let r = part1(TEST_INPUT)?;
        assert_eq!(r, 7);
        Ok(())
    }

    #[test]
    fn test_part2_machine1() -> Result<()> {
        let r = part2("[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}")?;
        assert_eq!(r, 10);
        Ok(())
    }

    #[test]
    fn test_part2_machine2() -> Result<()> {
        let r = part2("[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}")?;
        assert_eq!(r, 12);
        Ok(())
    }

    #[test]
    fn test_part2_machine3() -> Result<()> {
        let r = part2("[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}")?;
        assert_eq!(r, 11);
        Ok(())
    }


    #[test]
    fn test_part2() -> Result<()> {
        let r = part2(TEST_INPUT)?;
        assert_eq!(r, 33);
        Ok(())
    }
}

