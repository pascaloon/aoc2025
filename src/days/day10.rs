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
    let num_jolts = machine.jolts.len();
    let start_state: Vec<i32> = vec![0; num_jolts];
    let target_state = &machine.jolts;
    
    // Check if start is already the goal
    if start_state == *target_state {
        return 0;
    }
    
    // For admissible heuristic: max indices any button can affect
    let max_indices_per_button = machine.buttons.iter()
        .map(|b| b.0.count_ones())
        .max()
        .unwrap_or(1) as i32;
    
    // Priority queue: (priority, state, cost) with Reverse for min-heap
    let mut queue: BinaryHeap<Reverse<(i64, Vec<i32>, u64)>> = BinaryHeap::new();
    let mut visited: HashSet<Vec<i32>> = HashSet::new();
    
    visited.insert(start_state.clone());
    
    // Helper to apply a button: increment counters at button's indices
    let apply_button = |state: &Vec<i32>, btn: &Button| -> Vec<i32> {
        let mut new_state = state.clone();
        for i in 0..num_jolts {
            if (btn.0 >> i) & 1 == 1 {
                new_state[i] += 1;
            }
        }
        new_state
    };
    
    // Helper to compute heuristic: ceil(remaining_increments / max_indices_per_button)
    let heuristic = |state: &Vec<i32>| -> i64 {
        let remaining: i32 = target_state.iter().zip(state.iter())
            .map(|(t, c)| t - c)
            .sum();
        ((remaining + max_indices_per_button - 1) / max_indices_per_button) as i64
    };
    
    // Initialize queue with first button presses
    for btn in machine.buttons.iter() {
        let new_state = apply_button(&start_state, btn);
        let cost = 1u64;
        let priority = cost as i64 + heuristic(&new_state);
        queue.push(Reverse((priority, new_state, cost)));
    }

    while let Some(Reverse((_, current_state, cost))) = queue.pop() {
        if !visited.insert(current_state.clone()) {
            continue; // Already visited
        }
        
        if current_state.eq(target_state) {
            return cost;
        }
        
        //println!("[{}] Current state: {:?}", cost, current_state);

        for btn in machine.buttons.iter() {
            let new_state = apply_button(&current_state, btn);
            
            // Prune: skip if any counter exceeds target (can't decrease)
            let valid = new_state.iter().zip(target_state.iter())
                .all(|(c, t)| c <= t);
            
            if valid && !visited.contains(&new_state) {
                let new_cost = cost + 1;
                let priority = new_cost as i64 + heuristic(&new_state);
                queue.push(Reverse((priority, new_state, new_cost)));
            }
        }
    }
    unreachable!("No solution found")
}

#[derive(Debug, Clone, Copy)]
struct Button(u64);

#[derive(Debug, Clone)]
struct Machine {
    target_lights_state: u64,
    buttons: Vec<Button>,
    jolts: Vec<i32>,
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

    Ok(Machine {
        target_lights_state,
        buttons,
        jolts,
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
        assert_eq!(machine.jolts, vec![3, 5, 4, 7]);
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

