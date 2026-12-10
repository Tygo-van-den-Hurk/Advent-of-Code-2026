//! Main CLI

use ::advent_of_code_2026::prelude::*;
use ::advent_of_code_2026::*;
use self::{Day::*, Part::*};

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

    /// Day 8 for this year
    #[value(name = "day_8")]
    Day8,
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
        Day1 => day_1::INPUT,
        Day2 => day_2::INPUT,
        Day3 => day_3::INPUT,
        Day4 => day_4::INPUT,
        Day5 => day_5::INPUT,
        Day6 => day_6::INPUT,
        Day7 => day_7::INPUT,
        Day8 => day_8::INPUT,
    }
}

fn run(args: &Args) -> Box<dyn Debug> {
    let input = get_input(&args);
    match args.day {
        Day1 => match args.part {
            Part1 => Box::new(day_1::part_1::solve(input)),
            Part2 => Box::new(day_1::part_2::solve(input)),
        }
        
        Day2 => match args.part {
            Part1 => Box::new(day_2::part_1::solve(input)),
            Part2 => Box::new(day_2::part_2::solve(input)),
        },

        Day3 => match args.part {
            Part1 => Box::new(day_3::part_1::solve(input)),
            Part2 => Box::new(day_3::part_2::solve(input)),
        },
        
        Day4 => match args.part {
            Part1 => Box::new(day_4::part_1::solve(input)),
            Part2 => Box::new(day_4::part_2::solve(input)),
        },

        Day5 => match args.part {
            Part1 => Box::new(day_5::part_1::solve(input)),
            Part2 => Box::new(day_5::part_2::solve(input)),
        },

        Day6 => match args.part {
            Part1 => Box::new(day_6::part_1::solve(input)),
            Part2 => Box::new(day_6::part_2::solve(input)),
        },

        Day7 => match args.part {
            Part1 => Box::new(day_7::part_1::solve(input)),
            Part2 => Box::new(day_7::part_2::solve(input)),
        },

        Day8 => match args.part {
            Part1 => Box::new(day_8::part_1::solve(input)),
            Part2 => Box::new(day_8::part_2::solve(input)),
        },
    }
}

fn main() {
    let args = Args::parse();
    println!("{:?}", run(&args));
}
