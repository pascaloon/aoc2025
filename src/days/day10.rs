#![allow(dead_code)]

use anyhow::{Context, Result};
use std::collections::{BinaryHeap, HashSet};
use std::cmp::Reverse;
use z3::ast::Ast;
use z3::{Config, Context as Z3Context, Optimize, SatResult};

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
    for (i, machine) in machines.iter().enumerate() {
        //println!("Machine {i}...");
        total_least_amount_of_button_presses += compute_least_amount_of_button_presses_z3(machine);
    }
    Ok(total_least_amount_of_button_presses as i64)
}

/// Use Z3 SMT solver to find the minimum number of button presses
/// This is an integer linear programming problem:
/// - Variables: x_i = number of times button i is pressed (non-negative integer)
/// - Constraints: for each joltage counter j, sum of x_i where button i affects j = target[j]
/// - Objective: minimize sum of all x_i
fn compute_least_amount_of_button_presses_z3(machine: &Machine) -> u64 {
    let cfg = Config::new();
    let ctx = Z3Context::new(&cfg);
    let opt = Optimize::new(&ctx);

    // Create integer variables for each button (number of times pressed)
    let button_vars: Vec<z3::ast::Int> = machine
        .buttons
        .iter()
        .enumerate()
        .map(|(i, _)| z3::ast::Int::new_const(&ctx, format!("btn_{}", i)))
        .collect();

    // Each button press count must be non-negative
    let zero = z3::ast::Int::from_i64(&ctx, 0);
    for var in &button_vars {
        opt.assert(&var.ge(&zero));
    }

    // For each joltage counter, the sum of button presses affecting it must equal the target
    for counter_idx in 0..machine.num_jolts {
        let target_value = get_jolt(machine.jolts, counter_idx) as i64;
        let target = z3::ast::Int::from_i64(&ctx, target_value);

        // Sum all button presses that affect this counter
        let mut sum_terms: Vec<&z3::ast::Int> = Vec::new();
        for (btn_idx, btn) in machine.buttons.iter().enumerate() {
            // Check if this button affects this counter
            if btn.0 & (1 << counter_idx) != 0 {
                sum_terms.push(&button_vars[btn_idx]);
            }
        }

        if sum_terms.is_empty() {
            // No button affects this counter - target must be 0
            if target_value != 0 {
                panic!("Counter {} has target {} but no button affects it", counter_idx, target_value);
            }
        } else {
            // Create the sum constraint
            let sum = z3::ast::Int::add(&ctx, &sum_terms);
            opt.assert(&sum._eq(&target));
        }
    }

    // Minimize total button presses
    let all_vars: Vec<&z3::ast::Int> = button_vars.iter().collect();
    let total_presses = z3::ast::Int::add(&ctx, &all_vars);
    opt.minimize(&total_presses);

    // Solve
    match opt.check(&[]) {
        SatResult::Sat => {
            let model = opt.get_model().expect("Model should exist after SAT");
            let result = model.eval(&total_presses, true).expect("Should be able to evaluate total");
            result.as_i64().expect("Result should be an integer") as u64
        }
        SatResult::Unsat => {
            panic!("No solution found - constraints are unsatisfiable");
        }
        SatResult::Unknown => {
            panic!("Z3 returned unknown");
        }
    }
}

/// Apply a button press to a jolt state: increment counters indicated by button mask
#[inline]
fn apply_button_to_jolts(state: u128, btn: &Button, num_counters: usize) -> u128 {
    let mut new_state = state;
    for i in 0..num_counters {
        if btn.0 & (1 << i) != 0 {
            let current = get_jolt(new_state, i);
            // Clear old value and set new value (increment by 1)
            new_state &= !(JOLT_MASK << (i as u32 * BITS_PER_JOLT));
            new_state |= ((current + 1) as u128 & JOLT_MASK) << (i as u32 * BITS_PER_JOLT);
        }
    }
    new_state
}

/// Check if any counter in state exceeds the corresponding target
#[inline]
fn exceeds_jolt_target(state: u128, target: u128, num_counters: usize) -> bool {
    for i in 0..num_counters {
        if get_jolt(state, i) > get_jolt(target, i) {
            return true;
        }
    }
    false
}

/// Admissible heuristic: max remaining value across all counters
/// (since each button press can increment each counter by at most 1)
#[inline]
fn jolt_heuristic(state: u128, target: u128, num_counters: usize) -> u64 {
    let mut max_remaining = 0u64;
    for i in 0..num_counters {
        let current = get_jolt(state, i) as u64;
        let goal = get_jolt(target, i) as u64;
        if goal > current {
            max_remaining = max_remaining.max(goal - current);
        }
    }
    max_remaining
}

fn compute_least_amount_of_button_presses_jolts(machine: &Machine) -> u64 {
    let num_counters = machine.num_jolts;
    let target = machine.jolts;

    // Start state: all counters = 0
    let start_state: u128 = 0;

    // Check if start is already the goal
    if start_state == target {
        return 0;
    }

    // Priority queue: Reverse((priority, state, cost)) for min-heap behavior
    // priority = cost + heuristic (A* f = g + h)
    let mut queue: BinaryHeap<Reverse<(u64, u128, u64)>> = BinaryHeap::new();
    let mut visited: HashSet<u128> = HashSet::new();

    visited.insert(start_state);

    for btn in machine.buttons.iter() {
        let new_state = apply_button_to_jolts(start_state, btn, num_counters);
        if !exceeds_jolt_target(new_state, target, num_counters) {
            let cost = 1u64;
            let h = jolt_heuristic(new_state, target, num_counters);
            let priority = cost + h;
            queue.push(Reverse((priority, new_state, cost)));
        }
    }

    while let Some(Reverse((_, current_state, cost))) = queue.pop() {
        if !visited.insert(current_state) {
            continue; // Already visited with lower or equal cost
        }

        if current_state == target {
            return cost;
        }

        for btn in machine.buttons.iter() {
            let new_state = apply_button_to_jolts(current_state, btn, num_counters);
            if !exceeds_jolt_target(new_state, target, num_counters) && !visited.contains(&new_state) {
                let new_cost = cost + 1;
                let h = jolt_heuristic(new_state, target, num_counters);
                let priority = new_cost + h;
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


