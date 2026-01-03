mod days;
pub mod utils;

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Parser)]
#[command(name = "aoc2025")]
#[command(about = "Advent of Code 2025 Runner", long_about = None)]
struct Args {
    /// Day to run (1-25)
    #[arg(short, long)]
    day: u8,

    /// Part to run (1 or 2)
    #[arg(short, long, default_value_t = 1)]
    part: u8,
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("Running Day {} Part {}", args.day, args.part);

    match args.day {
        1 => days::day01::run(include_str!("days/day01.txt"), args.part)
            .context("Failed to run day 1")?,
        2 => days::day02::run(include_str!("days/day02.txt"), args.part)
            .context("Failed to run day 2")?,
        3 => days::day03::run(include_str!("days/day03.txt"), args.part)
            .context("Failed to run day 3")?,
        4 => days::day04::run(include_str!("days/day04.txt"), args.part)
            .context("Failed to run day 4")?,
        5 => days::day05::run(include_str!("days/day05.txt"), args.part)
            .context("Failed to run day 5")?,
        6 => days::day06::run(include_str!("days/day06.txt"), args.part)
            .context("Failed to run day 6")?,
        7 => days::day07::run(include_str!("days/day07.txt"), args.part)
            .context("Failed to run day 7")?,
        8 => days::day08::run(include_str!("days/day08.txt"), args.part)
            .context("Failed to run day 8")?,
        9 => days::day09::run(include_str!("days/day09.txt"), args.part)
            .context("Failed to run day 9")?,
        10 => days::day10::run(include_str!("days/day10.txt"), args.part)
            .context("Failed to run day 10")?,
        11 => days::day11::run(include_str!("days/day11.txt"), args.part)
            .context("Failed to run day 11")?,
        12 => days::day12::run(include_str!("days/day12.txt"), args.part)
            .context("Failed to run day 12")?,
        _ => anyhow::bail!("Day {} not implemented or invalid", args.day),
    }

    Ok(())
}
