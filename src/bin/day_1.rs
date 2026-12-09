//! # Advent of Code: Day 1
//! 
//! There are only six more types of things that the Elves need to find and
//! load on the train before it can depart. All of the crates, tanks, boxes,
//! and bins are labeled with the ID number of the type of thing they contain;
//! the Elves have even found a list of each container's ID number (your
//! puzzle input) for you to reference.
//! 
//! Unfortunately, although there was clearly a careful inventory management
//! system at work here once, those records seem to have been lost, and so
//! nobody remembers what each ID actually means.
//! 
//! You approach a group of Elves searching for the contraptions, gizmos, and
//! apparatuses. They have had no luck searching through the hundreds of
//! crates, but one of the Elves seems to recall that they used to have a lot
//! of apparatuses and gizmos and contraptions. 
//! 
//! Maybe there's a faster way to find what they're looking for: identify the
//! three most common IDs in the list. For example:
//!
//! ```Txt
//! 57
//! 57
//! 55
//! 57
//! 76
//! 78
//! 57
//! 45
//! 43
//! 78
//! 43
//! 76
//! 43
//! 78
//! 57
//! 45
//! 57
//! 76
//! 43
//! 43
//! 76
//! ```
//!
//! In this list, the three most common IDs are 76, 57, and 43. Surely, these
//! are the IDs for the gizmos, contraptions, and apparatuses! (Multiplying
//! these IDs together gives `186276`.)
//! 
//! Analyze your list of IDs. What do you get if you multiply together the
//! three IDs which appear most often?

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../../data/day-1.txt");

use advent_of_code_2026::prelude::*;

/// Module for the solver for part 1.
pub mod part_1 {
    use super::*;

    /// Solver for part 1.
    pub fn solve(input: &str) -> usize {
        type Map = HashMap<usize, usize>;
        let mut map: Map = HashMap::new();
        for line in input.lines() {
            if line.is_empty() { break; }
            let key = line.parse::<usize>().unwrap();
            *map.entry(key).or_default() += 1;
        }

        // Get the top 3 and multiply them
        map.iter()
            .sorted_by_key(|(_, value)| *value)
            .rev()
            .take(3)
            .map(|(key, _)| key)
            .fold(1, |result, current| result * current)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test() {
            let expected = 186276;
            let result = solve(TEST_INPUT);
            assert_eq!(
                result,
                expected,
                "expected {expected}, but found {result}"
            );
        }
    }
}


/// Module for the solver for part 2.
pub mod part_2 {
    use super::*;

    /// Solver for part 2.
    pub fn solve(input: &str) -> usize {
        type Map = HashMap<usize, usize>;
        let mut map: Map = HashMap::new();
        for line in input.lines() {
            if line.is_empty() { break; }
            let key = line.parse::<usize>().unwrap();
            *map.entry(key).or_default() += 1;
        }

        // Get the bottom 3 and multiply them
        map.iter()
            .sorted_by_key(|(_, value)| *value)
            .take(3)
            .map(|(key, _)| key)
            .fold(1, |result, current| result * current)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test() {
            let expected = 193050;
            let result = solve(TEST_INPUT);
            assert_eq!(
                result,
                expected,
                "expected {expected}, but found {result}"
            );
        }
    }
}

fn main() {
    let result = part_1::solve(INPUT);
    println!("result part 1: {result}");
    let result = part_2::solve(INPUT);
    println!("result part 2: {result}");
}

/// The puzzle test input.
pub const TEST_INPUT: &'static str = r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
"#;
