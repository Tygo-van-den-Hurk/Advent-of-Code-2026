//! # Advent of Code: Day 3
//! 
//! The train comes to a stop in a large, misty forest. The Elves are here for
//! petrichor, and they need the highest quality petrichor possible. The best
//! petrichor comes from natural forests, but the Elves are having trouble
//! remembering whether this part of the forest is natural or artificial.
//! 
//! The local afforestation protocols call for trees in artificial forests to
//! be somewhat evenly spaced, causing them to sometimes appear in predictable
//! arrangements. Even if the forest has been left unattended for a while,
//! these predictable arrangements can sometimes still be detected.
//! 
//! That's where you come in. The Elves hand you a map of all of the trees in
//! the area (your puzzle input).
//! 
//! The map is a grid where each position either contains a tree (#) or just
//! ground (.). Your job is to count the number of times that four trees occur
//! exactly at the four corners of a grid-aligned square.
//! 
//! For example, each of these small maps contains one square:
//! 
//! ```Txt
//! #...#
//! .....
//! .....
//! .....
//! #...#
//! ```
//! 
//! ```Txt
//! .#..#
//! .....
//! .....
//! .#..#
//! .....
//! ```
//! 
//! ```Txt
//! .....
//! .....
//! .##..
//! .##..
//! .....
//! ```
//! 
//! ```Txt
//! #.###
//! .##.#
//! ##.##
//! .#.#.
//! .##.#
//! ```
//! 
//! These maps each contain two squares:
//! 
//! ```Txt
//! #..#
//! .##.
//! .##.
//! #..#
//! ```
//! 
//! ```Txt
//! #...#
//! .....
//! ..#.#
//! .....
//! #.#.#
//! ```
//! 
//! ```Txt
//! #...#..
//! .......
//! ..#...#
//! .......
//! #...#..
//! .......
//! ..#...#
//! ```
//! 
//! ```Txt
//! .##..
//! .##.#
//! .....
//! #.##.
//! ..##.
//! ```
//! 
//! This map contains 5 squares (four small and one large):
//! 
//! ```Txt
//! #.#.#
//! .....
//! #.#.#
//! .....
//! #.#.#
//! ```
//! 
//! This map contains 30 squares:
//! 
//! ```Txt
//! #####
//! #####
//! #####
//! #####
//! #####
//! ```
//! 
//! Analyze your map of all the trees in the area. How many squares does the map contain?

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../../data/day-3.txt");

use ::advent_of_code_2026::prelude::*;

/// Module for the solver for part 1.
pub mod part_1 {

    /// Types of tiles
    #[derive(Hash, PartialEq, Eq, Debug)]
    pub enum Tile {
        Tree,
        Ground,
    }

    impl Tile {
        pub fn is_ground(&self) -> bool {
            match self {
                Self::Ground => true,
                _ => false,
            }
        }
    }

    impl TryFrom<char> for Tile {
        type Error = String;
    
        fn try_from(value: char) -> Result<Self, Self::Error> {
            match value {
                '#' => Ok(Self::Tree),
                '.' => Ok(Self::Ground),
                _ => Err(format!(
                    "no such tile type: '{value}'"
                )),
            }
        }
    }

    pub(crate) fn to_field(input: &str) -> Vec<Vec<Tile>> {
        let field: Vec<Vec<Tile>> = input
            .trim()
            .lines()
            .map(|line| line.chars().map(|letter| {
                Tile::try_from(letter)
                    .expect("input is not just dots and hashes")
            }).collect())
            .collect();

        // ensure they all have the same height/width.
        assert!(field.windows(2).fold(true, |result, rows| {
            result && (rows[0].len() == rows[1].len())
        }));

        field
    }

    /// Solver for part 1.
    pub fn solve(input: &str) -> usize {
        let field = to_field(input);
        let height = field.len();
        let width = field.get(0)
            .expect("Row has 0 columns")
            .len();
    
        // O(n^3) is fine...
        let mut total = 0;
        for y in 0..height {
            for x in 0..width {

                // Top left
                let tile = &field[y][x];
                if tile.is_ground() { continue }

                let rem = width - x;
                for len in 1..rem {
                    
                    // Top right
                    let top_right = &field[y][x + len];
                    if top_right.is_ground() { continue }
                    
                    // Bottom left
                    match field.get(y + len) {
                        None => continue,
                        Some(row) => match row.get(x) {
                            Some(tile) => if tile.is_ground() { continue },
                            None => continue,
                        },
                    }

                    // Bottom right
                    match field.get(y + len) {
                        None => continue,
                        Some(row) => match row.get(x + len) {
                            Some(tile) => if tile.is_ground() { continue },
                            None => continue,
                        },
                    }

                    total += 1;
                }
            }
        }

        total
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_5() {
            let input = "#.#.#\n.....\n#.#.#\n.....\n#.#.#";
            let result = solve(input);
            let expected = 5;
            assert_eq!(
                result,
                expected,
                "expected {expected}, but found {result}"
            );
        }

        #[test]
        fn test_30() {
            let input = "#####\n#####\n#####\n#####\n#####";
            let result = solve(input);
            let expected = 30;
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
        let field = part_1::to_field(input);

        let trees: HashSet<(i32, i32)> = field
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter().enumerate().filter_map(move |(x, tile)| {
                    (!tile.is_ground()).then_some((x as i32, y as i32))
                })
            })
            .collect();

        let mut total = 0;

        for &(ax, ay) in &trees {
            for &(bx, by) in &trees {
                let dx = bx - ax;
                let dy = by - ay;

                if dx == 0 && dy == 0 {
                    continue;
                }

                // Rotate the edge 90 degrees.
                let c = (bx - dy, by + dx);
                let d = (ax - dy, ay + dx);

                if trees.contains(&c) && trees.contains(&d) {
                    total += 1;
                }
            }
        }

        // Every square is counted exactly four times.
        total / 4
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn assert_eq(result: usize, expected: usize) {
            assert_eq!(
                result,
                expected,
                "expected {expected}, but found {result}"
            );
        }

        #[test]
        fn test_1() {
            let expected = 1;

            let input = "#...#\n.....\n.....\n.....\n#...#";
            let result = solve(input);
            assert_eq(result, expected);

            let input = ".#...\n....#\n.....\n#....\n...#.";
            let result = solve(input);
            assert_eq(result, expected);

            let input = "..#..\n.....\n#...#\n.....\n..#..";
            let result = solve(input);
            assert_eq(result, expected);

            let input = "....#..\n.......\n#......\n.......\n......#\n.......\n..#....";
            let result = solve(input);
            assert_eq(result, expected);
        }
        
        #[test]
        fn test_5() {
            let expected = 5;
            let input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
            let result = solve(input);
            assert_eq(result, expected);
        }

        #[test]
        fn test_6() {
            let expected = 6;

            let input = "#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#";
            let result = solve(input);
            assert_eq(result, expected);


            let input = "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..";
            let result = solve(input);
            assert_eq(result, expected);
        }

        #[test]
        fn test_196() {
            let expected = 196;
            let input = "#######\n#######\n#######\n#######\n#######\n#######\n#######";
            let result = solve(input);
            assert_eq(result, expected);
        }
    }
}

fn main() {
    let result = part_1::solve(INPUT);
    println!("result part 1: {result}");
    let result = part_2::solve(INPUT);
    println!("result part 2: {result}")
}
