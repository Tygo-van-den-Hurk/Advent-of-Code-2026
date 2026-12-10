//! # Advent of Code: Day 8
//! This mountain pass is the only entrance to a large underground neutrino
//! collector, and so the Elves made sure to put a dedicated train station here
//! for easy neutrino transportation.
//! 
//! To access the facility, you need to know a special word which acts as the
//! password for the pass. The pass password word used to be too easy to guess, so now the Elves instead generate it anticryptographically from a seed and some parameters (your puzzle input). Once generated, you can pass the pass password word challenge by passing the pass password word to the pass facility warden.
//! 
//! The seed is a small string of letters that act as the starting point for the string extension algorithm. The algorithm lets you generate a much longer string of letters from the seed. The parameters tell you which letters in the much longer string are the actual password.
//! 
//! The algorithm extends the seed into a much longer string over a series of steps. Each step takes the string from the previous step as input and produces a new, longer string. (On step 1, there is no previous step, and so its input is the seed.)
//! 
//! On each step N (starting with N=1), find the N letters that start from the Nth letter in the string, and copy those letters in the reverse order to the end of the string. So, step 1 would use just the first letter of the string, step 2 would use the 2 letters starting with the 2nd letter in the string, step 3 would use the 3 letters starting with the 3rd letter in the string, and so on.
//! 
//! For example, suppose you had the following situation:
//! 
//! ```Txt
//! Seed: abcde
//! Password start: 60
//! Password length: 8
//! ```
//! 
//! First, use the algorithm to extend the seed until it is long enough to contain the password. In this diagram, ^ points at the letters that are about to be copied, and v points at where those letters ended up (in reverse order) after that step completed:
//! 
//! ```Txt
//! Step 1:
//! abcde
//! ^    v
//! abcdea
//! 
//! Step 2:
//! abcdea
//!  ^^   vv
//! abcdeacb
//! 
//! Step 3:
//! abcdeacb
//!   ^^^   vvv
//! abcdeacbedc
//! 
//! Step 4:
//! abcdeacbedc
//!    ^^^^    vvvv
//! abcdeacbedccaed
//! 
//! Step 5:
//! abcdeacbedccaed
//!     ^^^^^      vvvvv
//! abcdeacbedccaedebcae
//! 
//! Step 6:
//! abcdeacbedccaedebcae
//!      ^^^^^^         vvvvvv
//! abcdeacbedccaedebcaecdebca
//! 
//! Step 7:
//! abcdeacbedccaedebcaecdebca
//!       ^^^^^^^             vvvvvvv
//! abcdeacbedccaedebcaecdebcaaccdebc
//! 
//! Step 8:
//! abcdeacbedccaedebcaecdebcaaccdebc
//!        ^^^^^^^^                  vvvvvvvv
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
//! 
//! Step 9:
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb
//!         ^^^^^^^^^                        vvvvvvvvv
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
//! 
//! Step 10:
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccde
//!          ^^^^^^^^^^                               vvvvvvvvvv
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
//! 
//! Step 11:
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccd
//!           ^^^^^^^^^^^                                       vvvvvvvvvvv
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
//! ```
//! 
//! Once the string is long enough to contain the password, it can be read from the string based on the "Password start" and "Password length" parameters:
//! 
//! Password starting at 60th letter, 8 letters long:
//! abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc
//!                                                            ^^^^^^^^
//! 
//! So, in this example, the password is dceacbed.
//! 
//! Using the seed, password start, and password length given to you by the Elves, what is the password?

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../data/day-8.txt");

use crate::prelude::*;

#[aoc(day8, part1)]
fn solve_part_1(input: &str) -> String {
    part_1::solve(input)
}

/// Module for the solver for part 1.
pub mod part_1 {
    use super::*;
    
    /// Solver for part 1.
    pub fn solve(input: &str) -> String {
        let mut lines = input.trim()
            .lines();
    
        let seed = lines.next().expect("no seed");
        let prefix = "Seed: ";
        assert!(seed.starts_with(prefix));
        let seed = seed.trim_start_matches(prefix);

        let start = lines.next().expect("no start");
        let prefix = "Password start: ";
        assert!(start.starts_with(prefix));
        let start = start.trim_start_matches(prefix)
            .parse::<usize>()
            .expect("could not parse start index") - 1;

        let length = lines.next().expect("no length");
        let prefix = "Password length: ";
        assert!(length.starts_with(prefix));
        let length = length.trim_start_matches(prefix)
            .parse::<usize>()
            .expect("could not parse password length");

        let minimum_string_length = start + length;
        let mut buffer = String::with_capacity(start + 3 * length);
        buffer.push_str(seed);

        let mut window = 0;
        while buffer.len() < minimum_string_length {
            window += 1;
            let start = window - 1;
            let suffix: String = buffer.chars().skip(start).take(window).collect();
            buffer.extend(suffix.chars().rev());
        }

        buffer.chars().skip(start).take(length).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_solve() {
            let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";
            let result = solve(input);
            let expected = "dceacbed";
            assert_eq!(expected, result, "expected {expected:?}, found {result:?}");
        }
    }
}

/// Module for the solver for part 2.
pub mod part_2 {
    use super::*;
    
    /// Solver for part 2.
    pub fn solve(input: &str) -> usize {
        todo!()
    }
}
