//! # Advent of Code: Day 5
//! 
//! You leave the mountains of shipping containers and turn the corner to
//! arrive at some kind of large manufacturing facility. Although the facility
//! produces a vast assortment of useful components, what you're here for today
//! is multiple large tanks of magic smoke.
//! 
//! The Elves don't need any help loading the magic smoke onto the train, so
//! you spend a few minutes exploring the interesting machines in the facility.
//! In one room, a group of Elves is struggling to operate what appears to be
//! a normal microwave.
//! 
//! As you approach, you discover that the Elves are just trying to figure out
//! how to input the appropriate cook time for their lunch. Once you're close
//! enough to read the button labels, you immediately realize the problem: this
//! isn't actually a normal microwave at all. It's a fancy microwave.
//! 
//! Fancy microwaves are similar to normal microwaves. They have a screen which
//! can display digits, and they have buttons that let you input the cook time.
//! However, one important difference is that fancy microwaves have unusual
//! buttons (for optimized product experience ergonomics, apparently).
//! 
//! The screen initially displays the value 0. The available buttons (your
//! puzzle input) might be any of the following, where A and B are placeholders
//! for numbers:
//! 
//! - `[A]`: When pressed, appends `A` to the displayed value. (If the
//!   displayed value was 0, it is replaced with `A` instead.) So, if the
//!   screen currently shows 0, pushing `[3]` once would change the value to
//!   3, and pushing it a second time would change the value to 33.
//! - `[*A]`: When pressed, multiplies the displayed value by `A`. If the
//!   screen currently shows 0, pushing `[*11]` once would leave the value
//!   as 0; if the screen currently shows 123, pushing `[*11]` would change the
//!   value to 1353.
//! - `[/A]`: When pressed, divides the displayed value by `A`, rounded down.
//!   If the screen currently shows 118, pushing [/7] would change the value to
//!   16; pushing `[/7]` again would change the value to 2.
//! - `[A->B]`: When pressed, replaces all instances of A in the displayed
//!    value with `B`. If the screen currently shows 101, pushing `[1->8]`
//!    would change the value to 808. If the screen currently shows 0, pushing
//!   `[0->8]` would change the value to 8.
//! - `[oct]`: When pressed, replaces the displayed value with the digits of
//!   its octal representation. If the screen currently shows 123, pushing
//!   `[oct]` would change the value to 173; pushing [oct] a second time would
//!   change the value to 255.
//! - `[bksp]`: When pressed, removes the rightmost digit of the displayed
//!   value. (If the displayed value only had one digit, the value becomes 0
//!   instead.) If the screen currently shows 26, pushing `[bksp]` would change
//!   the value to 2; pushing `[bksp]` a second time would change the value to
//!   0, and pushing `[bksp]` again would leave the value as 0.
//! 
//! Rather than call you every time they want to cook something in the
//! microwave, the Elves would like to know every number that they can reach
//! with at most three button presses (starting from the screen displaying 0).
//! 
//! For example, suppose the fancy microwave had these buttons:
//! 
//! ```Txt
//! [9] [*9] [/2] [1->9] [oct] [bksp]
//! ```
//! 
//! Starting from 0, you could obtain the following numbers with at most three
//! button presses (where each number is followed by an example method to
//! obtain it):
//! 
//! ```Txt
//! 0: (no buttons pushed)
//! 1: [9][oct][bksp]
//! 2: [9][/2][/2]
//! 4: [9][/2]
//! 5: [9][oct][/2]
//! 8: [9][*9][bksp]
//! 9: [9]
//! 11: [9][oct]
//! 13: [9][oct][oct]
//! 36: [9][/2][*9]
//! 40: [9][*9][/2]
//! 49: [9][9][/2]
//! 81: [9][*9]
//! 89: [9][*9][1->9]
//! 99: [9][9]
//! 119: [9][oct][9]
//! 121: [9][*9][oct]
//! 143: [9][9][oct]
//! 729: [9][*9][*9]
//! 819: [9][*9][9]
//! 891: [9][9][*9]
//! 999: [9][9][9]
//! ```
//! 
//! The sum of all of these numbers (counting each distinct number only once)
//! is 4268.
//! 
//! Considering just the buttons on the Elves' fancy microwave, what is the sum
//! of every number reachable in at most three button presses?
//! 

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../data/day-5.txt");

use crate::prelude::*;
crate::day! { day5 }

/// Module for the solver for part 1.
pub mod part_1 {
    use super::*;

    /// Instructions to manipulate the microwave.
    #[derive(Hash, Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Instruction {
        /// `[A]`: When pressed, appends A to the displayed value. (If the
        /// displayed value was 0, it is replaced with A instead.) So, if the
        /// screen currently shows 0, pushing `[3]` once would change the value
        /// to 3, and pushing it a second time would change the value to 33.
        Append(usize),
        /// `[*A]`: When pressed, multiplies the displayed value by A. If the
        /// screen currently shows 0, pushing `[*11]` once would leave the
        /// value as 0; if the screen currently shows 123, pushing `[*11]`
        /// would change the value to 1353.
        Multiply(usize),
        /// `[/A]`: When pressed, divides the displayed value by A, rounded
        /// down. If the screen currently shows 118, pushing `[/7]` would
        /// change the value to 16; pushing `[/7]` again would change the value
        /// to 2.
        Divide(usize),
        /// `[oct]`: When pressed, replaces the displayed value with the digits
        /// of its octal representation. If the screen currently shows 123,
        /// pushing `[oct]` would change the value to 173; pushing `[oct]` a
        /// second time would change the value to 255.
        Octal,
        /// `[A->B]`: When pressed, replaces all instances of `A` in the
        /// displayed value with B. If the screen currently shows 101, pushing
        /// `[1->8]` would change the value to 808. If the screen currently
        /// shows 0, pushing `[0->8]` would change the value to 8.
        Replace(usize, usize),
        /// `[bksp]`: When pressed, removes the rightmost digit of the
        /// displayed value. (If the displayed value only had one digit, the
        /// value becomes 0 instead.) If the screen currently shows 26, pushing
        /// `[bksp]` would change the value to 2; pushing [bksp] a second time
        /// would change the value to 0, and pushing [bksp] again would leave
        /// the value as 0.
        BackSpace,
    }

    impl Instruction {
        
        /// The regex to recognize multiply instructions.
        pub(crate) const MULTIPLY_REGEX: LazyLock<Regex> = LazyLock::new(|| {
            let regex = Regex::new(r"\[\*(\d+)\]");
            regex.expect("multiply regex was malformed")
        });

        /// The regex to recognize multiply instructions.
        pub(crate) const DIVIDE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
            let regex = Regex::new(r"\[/(\d+)\]");
            regex.expect("multiply regex was malformed")
        });

        /// The regex to recognize append instructions.
        pub(crate) const APPEND_REGEX: LazyLock<Regex> = LazyLock::new(|| {
            let regex = Regex::new(r"\[(\d+)\]");
            regex.expect("append regex was malformed")
        });

        /// The regex to recognize replace instructions.
        pub(crate) const REPLACE_REGEX: LazyLock<Regex> = LazyLock::new(|| {
            let regex = Regex::new(r"\[(\d+)->(\d+)\]");
            regex.expect("replace regex was malformed")
        });

        pub fn apply(self,) {

        }
    }

    impl fmt::Display for Instruction {
        fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::Append(n) => write!(fmt, "[{n}]"),
                Self::Divide(n) => write!(fmt, "[/{n}]"),
                Self::Multiply(n) => write!(fmt, "[*{n}]"),
                Self::Replace(a, b) => write!(fmt, "[{a}->{b}]"),
                Self::BackSpace => fmt.write_str("[bksp]"),
                Self::Octal => fmt.write_str("[oct]"),
            }
        }
    }

    impl<U> Add<U> for Instruction
    where
        U: FromStr<Err: Debug>
            + Debug + Octal
            + Mul<usize, Output = U>
            + Div<usize, Output = U>,
    {
        type Output = U;

        fn add(self, rhs: U) -> Self::Output {
            &self + rhs
        }
    }

    impl<U> Add<U> for &Instruction
    where 
        U: FromStr<Err: Debug>
            + Debug + Octal
            + Mul<usize, Output = U>
            + Div<usize, Output = U>, 
    {
        type Output = U;

        fn add(self, rhs: U) -> Self::Output {
            match self {
                Instruction::Append(n) => format!("{rhs:?}{n:?}")
                    .parse()
                    .expect("not a number"),

                Instruction::Divide(n) => rhs / *n,
                Instruction::Multiply(n) => rhs * *n,
                
                Instruction::Replace(a, b) => format!("{rhs:?}")
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .expect("not a number"),
                
                Instruction::Octal => format!("{rhs:o}")
                    .parse()
                    .expect("not a number"),

                Instruction::BackSpace => {
                    let mut rhs = format!("{rhs:?}");
                    rhs.pop();
                    let rhs = if rhs.is_empty() { "0" } else { &rhs };
                    rhs.parse().expect("not a number")
                },
            }
        }
    }

    impl AddAssign<&Instruction> for usize {
        fn add_assign(&mut self, rhs: &Instruction) {
            *self = rhs + *self;
        }
    }

    impl AddAssign<Instruction> for usize {
        fn add_assign(&mut self, rhs: Instruction) {
            *self = &rhs + *self;
        }
    }

    impl<'a> TryFrom<&'a str> for Instruction {
        type Error = ::anyhow::Error;
        
        fn try_from(value: &'a str) -> Result<Self, Self::Error> {
            const FIRST_CAPTURE: usize = 1;
            const SECOND_CAPTURE: usize = 2;

            if value == "[oct]" { 
                return Ok(Self::Octal);
            } 
            
            if value == "[bksp]" { 
                return Ok(Self::BackSpace);
            } 

            let regex = Self::MULTIPLY_REGEX;
            if let Some(matches) = regex.captures(value) {
                let inner = matches.get(FIRST_CAPTURE)
                    .context("no usize in")?
                    .as_str()
                    .parse()
                    .context("not a usize")?;

                return Ok(Self::Multiply(inner))
            }

            let regex = Self::DIVIDE_REGEX;
            if let Some(matches) = regex.captures(value) {
                let inner = matches.get(FIRST_CAPTURE)
                    .context("no usize in")?
                    .as_str()
                    .parse()
                    .context("not a usize")?;

                return Ok(Self::Divide(inner))
            }

            let regex = Self::REPLACE_REGEX;
            if let Some(matches) = regex.captures(value) {

                let inner = matches.get(FIRST_CAPTURE)
                    .context("no usize in")?
                    .as_str()
                    .parse()
                    .context("not a usize")?;
                
                let target = matches.get(SECOND_CAPTURE)
                    .context("no usize in")?
                    .as_str()
                    .parse()
                    .context("not a usize")?;

                return Ok(Self::Replace(inner, target))
            }

            let regex = Self::APPEND_REGEX;
            if let Some(matches) = regex.captures(value) {
                let inner = matches.get(FIRST_CAPTURE)
                    .context("no usize in")?
                    .as_str()
                    .parse()
                    .context("not a usize")?;

                return Ok(Self::Append(inner))
            }

            Err(::anyhow::Error::msg(format!(
                "none of the variants matched; unknown Instruction: {}",
                value
            )))
        }
    }

    fn permutations<T: Copy>(slice: &[T; 3]) -> [[T; 3]; 6] {
        let [a, b, c] = *slice;
        [
            [a, b, c],
            [a, c, b],
            [b, a, c],
            [b, c, a],
            [c, a, b],
            [c, b, a],
        ]
    }

    pub fn solve_rec(
        instructions: &Vec<Instruction>,
        mut thus_far: [Option<Instruction>; 3]
    ) -> HashSet<usize> {
        let mut result = HashSet::new();

        // Assume we're done
        for permutation in permutations(&thus_far) {
            let mut total = 0;
            for instruction in permutation {
                total += match instruction {
                    Some(instruction) => instruction,
                    None => continue,
                }
            }
            
            result.insert(total);
        }

        let index = if thus_far[0].is_none() {
            0
        } else if thus_far[1].is_none() {
            1
        } else if thus_far[2].is_none() {
            2
        } else {
            return result
        };

        for instruction in instructions {
            thus_far[index] = Some(*instruction);
            let rec_results = solve_rec(instructions, thus_far);
            result.extend(rec_results);
        }

        result
    }

    /// Solver for part 1.
    pub fn solve(input: &str) -> usize {
        let instructions: Vec<Instruction> = input.trim()
            .split_whitespace()
            .map(|string| Instruction::try_from(string))
            .map(|result| result.expect("could not parse instruction"))
            .collect();
        
        solve_rec(&instructions, [None; 3]).iter().sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_solve() {
            let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
            let result = part_1::solve(input);
            let expected = 4268;
            assert_eq!(expected, result, "expected {expected}, found {result}");
        }

        #[test]
        fn test_instruction() {
            let input = "[bksp]";
            let expected = Instruction::BackSpace;
            let result = Instruction::try_from(input);
            let result = result.expect("could not parse str into Instruction");
            assert_eq!(expected, result, "expected {expected}, found {result}");
            assert_eq!(input, format!("{result}"), "input str not eq output str");

            let input = "[oct]";
            let expected = Instruction::Octal;
            let result = Instruction::try_from(input);
            let result = result.expect("could not parse str into Instruction");
            assert_eq!(expected, result, "expected {expected}, found {result}");
            assert_eq!(input, format!("{result}"), "input str not eq output str");

            let input = "[*123]";
            let expected = Instruction::Multiply(123);
            let result = Instruction::try_from(input);
            let result = result.expect("could not parse str into Instruction");
            assert_eq!(expected, result, "expected {expected}, found {result}");
            assert_eq!(input, format!("{result}"), "input str not eq output str");

            let input = "[45]";
            let expected = Instruction::Append(45);
            let result = Instruction::try_from(input);
            let result = result.expect("could not parse str into Instruction");
            assert_eq!(expected, result, "expected {expected}, found {result}");
            assert_eq!(input, format!("{result}"), "input str not eq output str");

            let input = "[/67]";
            let expected = Instruction::Divide(67);
            let result = Instruction::try_from(input);
            let result = result.expect("could not parse str into Instruction");
            assert_eq!(expected, result, "expected {expected}, found {result}");
            assert_eq!(input, format!("{result}"), "input str not eq output str");

            let input = "[8->9]";
            let expected = Instruction::Replace(8, 9);
            let result = Instruction::try_from(input);
            let result = result.expect("could not parse str into Instruction");
            assert_eq!(expected, result, "expected {expected}, found {result}");
            assert_eq!(input, format!("{result}"), "input str not eq output str");
        }

    }
}

/// Module for the solver for part 2.
pub mod part_2 {
    use crate::day_5::part_1::Instruction;

use super::*;
    
    /// Solver for part 2.
    pub fn solve(input: &str) -> usize {
        let instructions: Vec<Instruction> = input.trim()
            .split_whitespace()
            .map(|string| Instruction::try_from(string))
            .map(|result| result.expect("could not parse instruction"))
            .collect();
        
        // Fixed point calculation.
        let mut old = HashSet::new();
        old.insert(0);
        loop {
            let mut new = old.clone();
            for &number in &new.clone() {
                for &instruction in &instructions {
                    let result = instruction + number;
                    if result <= 9999 {
                        new.insert(result);
                    }
                }
            }

            if old.len() == new.len() { break } else { old = new }
        }
        
        old.into_iter().sum()
    }
}
