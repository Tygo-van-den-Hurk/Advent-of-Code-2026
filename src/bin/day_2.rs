//! # Advent of Code: Day 2
//! 
//! You ride the train to its first stop: a large farm surrounded by fields.
//! The Elves explain that you're not actually here for anything the farm
//! grows; apparently, this farm also collects thunder from passing storms.
//! This explains the surprisingly rumbly crates being loaded onto the train.
//! 
//! In an attempt to distance yourself from the noise, you take a walk and
//! explore some of the farm. After a few minutes, you come across some Elves
//! tinkering with an interesting-looking robot.
//! 
//! From a brief conversation, you learn that the robot's job is to follow a
//! long series of colorful waypoints, automatically watering, fertilizing, and
//! weeding as it travels. The Elves are trying to figure out how far the
//! robot's current program will take it.
//! 
//! The waypoints appear in a repeating pattern of six colors: red (r),
//! orange (o), yellow (y), green (g), blue (b), and violet (v). The robot
//! starts at a red waypoint. So, the first few waypoints look like this:
//! 
//! ```Txt
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
//! ```
//! 
//! The robot has a program (your puzzle input) which tells it which color of
//! waypoint to go to next. The robot always goes to the very next waypoint of
//! the indicated color. So, if the robot were at a red waypoint, an
//! instruction of o would cause it to travel a distance of 1 (to the waypoint
//! directly in front of it), while an instruction of r would cause it to
//! travel a distance of 6 before it found the next red waypoint.
//! 
//! For example, using `^` to mark the robot's current position, suppose the
//! robot had a program of `obbvb`:
//! 
//! ```Txt
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//! ^ initial robot position
//! /// 
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//!  ^ robot travels distance 1 to next orange waypoint
//! 
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//!     ^ robot travels distance 3 to next blue waypoint
//! 
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//!           ^ robot travels distance 6 to next blue waypoint
//! 
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//!            ^ robot travels distance 1 to next violet waypoint
//! 
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
//!                 ^ robot travels distance 5 to next blue waypoint
//! ```
//! 
//! After these instructions, the robot has traveled a total distance of 16.
//! 
//! Here are a few more examples:
//! 
//! - A robot with program `roygbv` would travel a total distance of 11.
//! - A robot with program `vbgyor` would travel a total distance of 30.
//! - A robot with program `vvvvvv` would travel a total distance of 35.
//! 
//! However, the robot's actual program is much longer. Starting at a red waypoint,
//! what distance would the program cause the robot to travel?

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../../data/day-2.txt");

use advent_of_code_2026::prelude::*;

/// Module for the solver for part 1.
pub mod part_1 {
    use super::*;
    
    /// The distance between 2 points.
    static DISTANCE: LazyLock<HashMap<(char, char), usize>> = LazyLock::new(|| {
        HashMap::from([
            (('r', 'o'), 1), (('o', 'y'), 1), (('y', 'g'), 1), (('g', 'b'), 1), (('b', 'v'), 1), (('v', 'r'), 1),
            (('r', 'y'), 2), (('o', 'g'), 2), (('y', 'b'), 2), (('g', 'v'), 2), (('b', 'r'), 2), (('v', 'o'), 2),
            (('r', 'g'), 3), (('o', 'b'), 3), (('y', 'v'), 3), (('g', 'r'), 3), (('b', 'o'), 3), (('v', 'y'), 3),
            (('r', 'b'), 4), (('o', 'v'), 4), (('y', 'r'), 4), (('g', 'o'), 4), (('b', 'y'), 4), (('v', 'g'), 4),
            (('r', 'v'), 5), (('o', 'r'), 5), (('y', 'o'), 5), (('g', 'y'), 5), (('b', 'g'), 5), (('v', 'b'), 5),
            (('r', 'r'), 6), (('o', 'o'), 6), (('y', 'y'), 6), (('g', 'g'), 6), (('b', 'b'), 6), (('v', 'v'), 6),
        ])
    });
    
    /// Solver for part 1.
    pub fn solve(input: &str) -> usize {
        let input = input.trim();
        let start = ::std::iter::once('r');
        let iter = start.chain(input.chars());
        iter.tuple_windows().fold(0, |total, (from, to)| {
            let distance = DISTANCE[&(from, to)];
            total + distance
        })
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_distance_v_r() {
            assert_eq!(DISTANCE[&('v', 'r')], 1)
        }

        #[test]
        fn test_roygbv() {
            let input = "roygbv";
            let expected = 11;
            assert_eq!(solve(input), expected);
        }

        #[test]
        fn test_vbgyor() {
            let input = "vbgyor";
            let expected = 30;
            assert_eq!(solve(input), expected);
        }

        #[test]
        fn test_distance_v_b() {
            assert_eq!(DISTANCE[&('v', 'b')], 5)
        }

        #[test]
        fn test_distance_r_r() {
            assert_eq!(DISTANCE[&('r', 'r')], 6)
        }

        #[test]
        fn test_obbvb() {
            let input = "obbvb";
            let expected = 16;
            let result = solve(input);
            assert_eq!(
                result,
                expected,
                "expected {expected}, but found {result}"
            );
        }
        
        #[test]
        fn test_vvvvvv() {
            let input = "vvvvvv";
            let expected = 35;
            let result = solve(input);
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
    
    static KEYS: [char; 6] = [ 'r', 'v', 'b', 'g', 'y', 'o' ];
    
    /// Solver for part 2.
    pub fn solve(input: &str) -> usize {
        let input = input.trim();
        let size = input.len();

        let mut map = HashMap::<char, usize>::new();
        for key in input.chars() {
            *map.entry(key).or_default() += 1
        }

        let mut output = String::with_capacity(size);
        'chars: for _ in 0..size {
            for key in KEYS.iter() {
                if let Some(value) = map.get_mut(&key) && *value > 0 {
                    *value -= 1;
                    output.push(*key);
                    continue 'chars;
                }
            }
        }

        part_1::solve(&output)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_vrvbvg() {
            assert_eq!(solve("vrvbvg"), 33)
        }

        #[test]
        fn test_groovyyoyo() {
            assert_eq!(solve("groovyyoyo"), 55)
        }

        #[test]
        fn test_roygbvroygbvroygbv() {
            assert_eq!(solve("roygbvroygbvroygbv"), 103)
        }
    }
}

fn main() {
    let result = part_1::solve(INPUT);
    println!("result part 1: {result}");
    let result = part_2::solve(INPUT);
    println!("result part 2: {result}");
}
