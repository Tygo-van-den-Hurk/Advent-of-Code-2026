//! # Advent of Code: Day 4
//! 
//! The ever-growing train slowly rolls to a stop near an array of shipping
//! containers at the top secret North Pole port. Although these containers
//! surely hold many useful things, the Elves are specifically looking for
//! a shipment of parabolas.
//! 
//! The shipping containers are normally well-organized, but things have fallen
//! into mild disarray due to the recent weather. Even the BarCodes on the
//! shipping containers have been too damaged to read clearly!
//! 
//! You'll need to repair the shipping container BarCodes before you can track
//! down the parabolas. You go to make a list of all of the existing BarCodes,
//! but one of the Elves seems to have anticipated this situation and has
//! already put together the list (your puzzle input) for you.
//! 
//! Each line of text in the list represents a single BarCode. BarCodes consist
//! of an ordered list of any of six colors: red (`r`), orange (`o`), yellow
//! (`y`), green (`g`), blue (`b`), and violet (`v`).
//! 
//! However, none of the BarCodes are in good condition, and parts of the
//! BarCodes can't be read at all; whenever a color can't be determined, a
//! question mark (`?`) is given instead.
//! 
//! For example:
//! 
//! ```Txt
//! rgbrgbrgbr
//! ?rv
//! o??v???y
//! ??bg?v??
//! ??b?????
//! ???
//! ```
//! 
//! Because of the damage, all of the BarCodes need to be reprinted. There is
//! a BarCode printer available, but it costs money to use due to a licensing
//! agreement nobody can quite remember.
//! 
//! Strangely, the BarCode printer charges money per instruction and not based
//! on the length of the BarCode being printed. Each instruction consists of a
//! single color, and once you push "print", it will repeat that list of
//! instructions until it has produced a BarCode of the desired length. (Once a
//! BarCode is printed, the printer's memory is cleared automatically, so you
//! can't reuse instructions between BarCodes.)
//! 
//! So, to produce the BarCode `rgbrgbrgbr`, you could provide the printer with
//! the instructions `rgbrgbrgbr`, but that would be more expensive than
//! necessary. Instead, you'll need to give it the shortest sequence of
//! instructions possible. If you provide the printer with merely `rgb`, then
//! it will repeat that sequence until the correct length is reached, producing
//! exactly the desired output of `rgbrgbrgbr` (the final `gb` or any future
//! `rgbs` are cut off automatically). So, the fewest instructions you could
//! give the BarCode printer to produce `rgbrgbrgbr` is 3.
//! 
//! The next BarCode, `?rv`, contains an illegible color. These colors probably
//! weren't important anyway, so you can have the BarCode printer produce any
//! color you like in those positions. So, while instructions like orv would
//! cause the BarCode to produce output matching the two known colors in the
//! correct positions, you can be more efficient; the instructions vr would
//! cost only 2 and produce the BarCode vrv (cutting off the next `rvrvrvr`...
//! ), matching all of the known colors in the BarCode you're trying to
//! replace.
//! 
//! The BarCode o??v???y requires a minimum of five instructions to reproduce,
//! such as `ovyvo`. These instructions would cause the BarCode printer to
//! produce `ovyvoovy`.
//! 
//! The BarCode `??bg?v??` requires a minimum of four instructions; one way to
//! do this is with `bvbg`, producing `bvbgbvbg`.
//! 
//! The BarCode `??b?????` requires a minimum of one instruction, `b`, which
//! produces `bbbbbbbb`.
//! 
//! The fully-illegible BarCode `???` can be replaced by sending the printer
//! any instructions, so the minimum number of required instructions is one
//! (like, for example, `r`, which would produce `rrr`).
//! 
//! So, in this example, the total number of instructions required to produce
//! every BarCode is 3 + 2 + 5 + 4 + 1 + 1 = 16.
//! 
//! Figure out the fewest number of instructions required to reprint each
//! BarCode in the list. What is the total number of required instructions?
//! 

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../../data/day-4.txt");

use ::advent_of_code_2026::prelude::*;

/// Module for the solver for part 1.
pub mod part_1 {
    use super::*;

    /// A piece of BarCode.
    #[derive(Hash, PartialEq, Eq, Debug, EnumIter, Clone, Copy)]
    pub enum BarCodeSegment {
        /// red (`r`),
        Red,
        /// orange (`o`),
        Orange,
        ///  yellow (`y`),
        Yellow,
        /// green (`g`), 
        Green,
        /// blue (`b`), 
        Blue,
        /// violet (`v`).
        Violet,
        /// unknown (`?`).
        Unknown,
    }

    impl BarCodeSegment {
        pub fn is_unknown(&self) -> bool {
            match self {
                Self::Unknown => true,
                _ => false,
            }
        }

        /// Iterates over all segment options that are not unknown.
        pub fn colors() -> impl Iterator<Item = Self> {
            <Self as IntoEnumIterator>::iter()
                .filter(|segment| !segment.is_unknown())
        }
    }

    impl fmt::Display for BarCodeSegment {
        fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
            fmt.write_str(match self {
                Self::Red => "r",
                Self::Orange => "o",
                Self::Yellow => "y",
                Self::Green => "g",
                Self::Blue => "b",
                Self::Violet => "v",
                Self::Unknown => "?",
            })
        }
    }

    impl TryFrom<char> for BarCodeSegment {
        type Error = ::anyhow::Error;
        fn try_from(value: char) -> Result<Self, Self::Error> {
            match value {
                'r' => Ok(Self::Red),
                'o' => Ok(Self::Orange),
                'y' => Ok(Self::Yellow),
                'g' => Ok(Self::Green),
                'b' => Ok(Self::Blue),
                'v' => Ok(Self::Violet),
                '?' | 'u' => Ok(Self::Unknown),
                _ => Err(::anyhow::anyhow!(
                    "invalid BarCode segment: '{value}'"
                )),
            }
        }
    }

    /// A full BarCode.
    #[derive(Hash, PartialEq, Eq, Debug, Clone)]
    pub struct BarCode {
        data: Vec<BarCodeSegment>,
    }
    
    impl BarCode {
        pub fn try_from_iter(
            iter: impl IntoIterator<Item = char>,
        ) -> Result<Self, anyhow::Error> {
            let data = iter
                .into_iter()
                .map(BarCodeSegment::try_from)
                .collect::<Result<Vec<_>, _>>()
                .context("could not create BarCode")?;

            Ok(Self { data })
        }
    }

    impl From<Vec<BarCodeSegment>> for BarCode {
        fn from(data: Vec<BarCodeSegment>) -> Self {
            Self { data }
        }
    }
    
    impl TryFrom<&str> for BarCode {
        type Error = ::anyhow::Error;

        fn try_from(value: &str) -> Result<Self, Self::Error> {
            Self::try_from_iter(value.chars())
        }
    }

    impl TryFrom<&[char]> for BarCode {
        type Error = ::anyhow::Error;

        fn try_from(value: &[char]) -> Result<Self, Self::Error> {
            Self::try_from_iter(value.iter().copied())
        }
    }
    
    impl fmt::Display for BarCode {
        fn fmt(&self, fmt: &mut fmt::Formatter<'_>) -> fmt::Result {
            for segment in self.data.iter() {
                write!(fmt, "{segment}")?;
            }

            Ok(())
        }
    }

    impl FromIterator<BarCodeSegment> for BarCode {
        fn from_iter<T: IntoIterator<Item = BarCodeSegment>>(iter: T) -> Self {
            Self { data: iter.into_iter().collect() }
        }
    }

    impl BarCode {
        
        pub fn value(&self) -> usize {
            for len in 1..=self.data.len() {
                let mut pattern = vec![None; len];

                let valid = self.data.iter().enumerate().all(|(index, segment)| {
                    if segment.is_unknown() {
                        return true;
                    }

                    let slot = &mut pattern[index % len];

                    match slot {
                        Some(existing) => existing == segment,
                        None => {
                            *slot = Some(*segment);
                            true
                        }
                    }
                });

                if valid {
                    return len;
                }
            }

            unreachable!()
        }
    }

    /// Solver for part 1.
    pub fn solve(input: &str) -> usize {
        let process = |line: &str| BarCode::try_from(line)
            .context("could not create BarCode")
            .expect("not a BarCode")
            .value();

        input.trim()
            .lines()
            .map(process)
            .sum()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_rgbrgbrgbr() {
            let input = "rgbrgbrgbr";
            let result = solve(input);
            let expected = 3;
            assert_eq!(
                result,
                expected,
                "expected {expected}, but found {result}"
            );
        }

        #[test]
        fn test_uubuuuuu() {
            let input = "??b?????";
            let result = solve(input);
            let expected = 1;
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
    use part_1::*;
    
    /// Solver for part 2.
    pub fn solve(input: &str) -> usize {
        input.chars()
            .filter(|c| *c != '\n')
            .map(BarCodeSegment::try_from)
            .map(|result| result.expect("Not a valid segment"))
            .collect::<BarCode>()
            .value()
    }
}

fn main() {
    let result = part_1::solve(INPUT);
    println!("result part 1: {result}");
    let result = part_2::solve(INPUT);
    println!("result part 2: {result}");
}
