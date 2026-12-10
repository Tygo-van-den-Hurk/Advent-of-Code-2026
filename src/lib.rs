//! ...

#[macro_export]
macro_rules! day {
    ($day:ident) => {
        #[aoc($day, part1)]
        fn solve_part_1(input: &str) -> usize {
            part_1::solve(input)
        }

        #[aoc($day, part2)]
        fn solve_part_2(input: &str) -> usize {
            part_2::solve(input)
        }
    };
}

pub mod day_1;
pub mod day_2;
pub mod day_3;
pub mod day_4;
pub mod day_5;
pub mod day_6;
pub mod day_7;
pub mod day_8;

/// Just a bunch of frequently used things.
pub mod prelude {
    pub use ::aoc_runner_derive::aoc;

    pub use ::rayon::prelude::*;
    
    pub use ::itertools::Itertools;

    pub use ::strum::IntoEnumIterator;
    pub use ::strum_macros::EnumIter;
    
    pub use ::anyhow::Context;

    pub use ::regex::Regex;

    pub use ::clap::Parser;
    pub use ::clap::ValueEnum;

    pub use ::std::collections::VecDeque;
    pub use ::std::collections::HashMap;
    pub use ::std::collections::HashSet;
    pub use ::std::sync::LazyLock;

    pub use ::std::ops::AddAssign;
    pub use ::std::ops::Add;
    pub use ::std::ops::Div;
    pub use ::std::ops::Mul;

    pub use ::std::fmt::Octal;
    pub use ::std::str::FromStr;
    pub use ::std::fmt::Debug;
    pub use ::std::fmt;

    pub use ::pest_derive::Parser as Pest;
    pub use ::pest::iterators::Pair;
    pub use ::pest::Parser as _;
}

::aoc_runner_derive::aoc_lib! { year = 2026 }
