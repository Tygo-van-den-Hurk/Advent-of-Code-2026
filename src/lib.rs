//! ...

/// Just a bunch of frequently used things.
pub mod prelude {
    pub use ::rayon::prelude::*;
    pub use ::itertools::Itertools;
    pub use ::std::collections::HashMap;
    pub use ::std::collections::HashSet;
    pub use ::strum::IntoEnumIterator;
    pub use ::strum_macros::EnumIter;
    pub use ::std::sync::LazyLock;
    pub use ::anyhow::Context;
    pub use ::std::ops::AddAssign;
    pub use ::std::ops::Add;
    pub use ::std::ops::Div;
    pub use ::std::ops::Mul;
    pub use ::regex::Regex;
    pub use ::std::fmt;
    pub use ::clap::Parser;
    pub use ::clap::ValueEnum;

    #[derive(ValueEnum, Clone, Debug)]
    pub enum Part {
        /// Part 1 for a given day.
        #[value(name = "part_1")]
        Part1,
        /// Part 2 for a given day
        #[value(name = "part_2")]
        Part2,
    }

    #[derive(Parser, Clone, Debug)]
    #[command(version, about, long_about = None)]
    pub struct DayArgs {
        /// What part to get the solution for.
        pub part: Part,
    }
}
