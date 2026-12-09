//! Main CLI

use advent_of_code_2026::prelude::*;

/// The part of the day the solution for.
#[derive(ValueEnum, Clone, Debug)]
pub enum Part {
    /// Part 1 for a given day.
    #[value(name = "part_1")]
    Part1,
    /// Part 2 for a given day
    #[value(name = "part_2")]
    Part2,
}

/// The day of the year to compute the solution for.
#[derive(ValueEnum, Clone, Debug)]
pub enum Day {
    
    /// Day 1 for this year
    #[value(name = "day_1")]
    Day1,

    /// Day 2 for this year
    #[value(name = "day_2")]
    Day2,

    /// Day 3 for this year
    #[value(name = "day_3")]
    Day3,

    /// Day 4 for this year
    #[value(name = "day_4")]
    Day4,

    /// Day 5 for this year
    #[value(name = "day_5")]
    Day5,

    /// Day 6 for this year
    #[value(name = "day_6")]
    Day6,

    /// Day 7 for this year
    #[value(name = "day_7")]
    Day7,
}

#[derive(Parser, Clone, Debug)]
#[command(version, about, long_about = None)]
pub struct Args {
    
    /// The day of the year to compute the solution for.
    pub day: Day,

    /// What part to get the solution for.
    pub part: Part,
}

/// Gets input for a given day.
fn get_input(args: &Args) -> &'static str {
    match args.day {
        Day::Day1 => ::advent_of_code_2026::day_1::INPUT,
        Day::Day2 => ::advent_of_code_2026::day_2::INPUT,
        Day::Day3 => ::advent_of_code_2026::day_3::INPUT,
        Day::Day4 => ::advent_of_code_2026::day_4::INPUT,
        Day::Day5 => ::advent_of_code_2026::day_5::INPUT,
        Day::Day6 => ::advent_of_code_2026::day_6::INPUT,
        Day::Day7 => ::advent_of_code_2026::day_7::INPUT,
    }
}

fn main() {
    let args = Args::parse();
    let input = get_input(&args);
    println!("{}", match args.day {
        
        Day::Day1 => match args.part {
            Part::Part1 => ::advent_of_code_2026::day_1::part_1::solve(input),
            Part::Part2 => ::advent_of_code_2026::day_1::part_2::solve(input),
        }
        
        Day::Day2 => match args.part {
            Part::Part1 => ::advent_of_code_2026::day_2::part_1::solve(input),
            Part::Part2 => ::advent_of_code_2026::day_2::part_2::solve(input),
        },

        Day::Day3 => match args.part {
            Part::Part1 => ::advent_of_code_2026::day_3::part_1::solve(input),
            Part::Part2 => ::advent_of_code_2026::day_3::part_2::solve(input),
        },
        
        Day::Day4 => match args.part {
            Part::Part1 => ::advent_of_code_2026::day_4::part_1::solve(input),
            Part::Part2 => ::advent_of_code_2026::day_4::part_2::solve(input),
        },

        Day::Day5 => match args.part {
            Part::Part1 => ::advent_of_code_2026::day_5::part_1::solve(input),
            Part::Part2 => ::advent_of_code_2026::day_5::part_2::solve(input),
        },

        Day::Day6 => match args.part {
            Part::Part1 => ::advent_of_code_2026::day_6::part_1::solve(input),
            Part::Part2 => ::advent_of_code_2026::day_6::part_2::solve(input),
        },

        Day::Day7 => match args.part {
            Part::Part1 => ::advent_of_code_2026::day_7::part_1::solve(input),
            Part::Part2 => ::advent_of_code_2026::day_7::part_2::solve(input),
        },
    })
}
