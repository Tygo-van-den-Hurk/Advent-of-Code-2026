//! # Advent of Code: Day 7

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../data/day-7.txt");

use crate::prelude::*;

#[aoc(day7, part1)]
fn solve_part_1(input: &str) -> String {
    let (x, y) = part_1::solve(input);
    format!("({x},{y})")
}

/// Module for the solver for part 1.
pub mod part_1 {
    use super::*;
    
    /// An identifier for a location.
    type Identifier<'a> = &'a str;

    /// A location given in `(x,y)`.
    type Location = (usize, usize);

    /// The displacement to move from a `Location` to another.
    type Displacement = (isize, isize);

    /// A direction to a location.
    #[derive(Pest, Clone, Debug, Hash, PartialEq, Eq)]
    #[grammar = "grammars/day_7.pest"]
    pub enum Direction<'a> {
        
        /// An absolute location with specified x and y coordinate.
        Absolute {
    
            /// The identifier this instruction is talking about.
            identifier: Identifier<'a>,

            /// The coordinate this location is at.
            location: Location,
        },

        /// An indirect location that depends on two other locations.
        Average {

            /// The identifier this instruction is talking about.
            identifier: Identifier<'a>,

            /// The two locations this direction depends on.
            between: (&'a str, &'a str),
        },

        /// An indirect location relative to another location.
        Relative {
            
            /// The identifier this instruction is talking about.
            identifier: Identifier<'a>,
            
            /// The amount to move from the identifiers location.
            displacement: Displacement,

            /// The identifier the displacement is measured from.
            source: Identifier<'a>,
        },
    }

    impl<'a> TryFrom<&'a str> for Direction<'a> {
        type Error = ::anyhow::Error;
        
        fn try_from(input: &'a str) -> Result<Self, Self::Error> {
            let expression = Direction::parse(Rule::Single, input)
                .context("could not parse rules")?
                .into_iter()
                .next()
                .ok_or(::anyhow::Error::msg("no expression in statement"))?;

            match expression.as_rule() {
                
                Rule::Absolute => {
                    
                    let inner = expression.into_inner();

                    let identifier = inner.find_first_tagged("identifier")
                        .ok_or(::anyhow::Error::msg("no identifier in expression"))?
                        .as_str();

                    let x = inner.find_first_tagged("x")
                        .ok_or(::anyhow::Error::msg("no x coordinate in expression"))?
                        .as_str()
                        .parse()
                        .context("could not parse x coordinate in expression")?;

                    let y = inner.find_first_tagged("y")
                        .ok_or(::anyhow::Error::msg("no y coordinate in expression"))?
                        .as_str()
                        .parse()
                        .context("could not parse y coordinate in expression")?;

                    Ok(Self::Absolute {
                        identifier, 
                        location: (x, y)
                    })
                },

                Rule::Average => {

                    let inner = expression.into_inner();
                    
                    let identifier = inner.find_first_tagged("identifier")
                        .ok_or(::anyhow::Error::msg("no identifier in expression"))?
                        .as_str();

                    let identifier_1 = inner.find_first_tagged("identifier_1")
                        .ok_or(::anyhow::Error::msg("no identifier_1 in expression"))?
                        .as_str();

                    let identifier_2 = inner.find_first_tagged("identifier_2")
                        .ok_or(::anyhow::Error::msg("no identifier_2 in expression"))?
                        .as_str();
                    
                    let between = (identifier_1, identifier_2);
                    Ok(Self::Average { identifier, between })
                },
                
                Rule::Relative => {

                    let inner = expression.into_inner();
                    
                    let identifier = inner.find_first_tagged("identifier")
                        .ok_or(::anyhow::Error::msg("no identifier in expression"))?
                        .as_str();

                    let source = inner.find_first_tagged("source")
                        .ok_or(::anyhow::Error::msg("no source in expression"))?
                        .as_str();

                    let x_direction = inner.find_first_tagged("x_direction")
                        .ok_or(::anyhow::Error::msg("no x direction in expression"))?
                        .as_str();

                    let x_direction = if x_direction == "+" { 1 } else { -1 };

                    let x = inner.find_first_tagged("x")
                        .ok_or(::anyhow::Error::msg("no x coordinate in expression"))?
                        .as_str()
                        .parse::<isize>()
                        .context("could not parse x coordinate in expression")?;

                    let y_direction = inner.find_first_tagged("y_direction")
                        .ok_or(::anyhow::Error::msg("no y direction in expression"))?
                        .as_str();

                    let y_direction = if y_direction == "+" { 1 } else { -1 };
                    
                    let y = inner.find_first_tagged("y")
                        .ok_or(::anyhow::Error::msg("no y coordinate in expression"))?
                        .as_str()
                        .parse::<isize>()
                        .context("could not parse y coordinate in expression")?;

                    let displacement = (x * x_direction, y * y_direction);
                    Ok(Self::Relative { identifier, source, displacement })
                },

                _ => unreachable!(
                    "this rule should not be nested in here"
                ),
            }
        }
    }

    impl<'a> Direction<'a> {

        /// Creates a new absolute `Direction`.
        pub fn absolute(identifier: &'a str, location: Location) -> Self {
            Self::Absolute { identifier, location }
        }

        /// Whether this is an absolute `Direction`.
        pub fn is_absolute(&self) -> bool {
            match self {
                Self::Absolute { .. } => true,
                _ => false,
            }
        }

        /// Returns the identifier this `Direction` belongs to.
        pub fn identifier(&self) -> &str {
            match self {
                Self::Absolute { identifier, .. } => identifier,
                Self::Relative { identifier, .. } => identifier,
                Self::Average { identifier, .. } => identifier,
            }
        }
    }

    fn solve_rec<'a, 'b>(
        directions: &'a HashMap<Identifier<'b>, Direction<'b>>,
        known: &mut HashMap<Identifier<'b>, Location>,
        target: &Identifier<'b>,
    ) -> ::anyhow::Result<Location> {
        if let Some(location) = known.get(target) {
            return Ok(*location);
        }

        let Some(direction) = directions.get(target) else {
            ::anyhow::bail!("no such target in directions: {target}");
        };

        match direction {
            Direction::Absolute { identifier, location } => {
                known.insert(identifier.clone(), *location);
                Ok(*location)
            }

            Direction::Average { identifier, between } => {
                let (identifier_1, identifier_2) = between;

                let (x1, y1) = solve_rec(directions, known, identifier_1)?;
                let (x2, y2) = solve_rec(directions, known, identifier_2)?;

                let location = ((x1 + x2) / 2, (y1 + y2) / 2);

                known.insert(identifier.clone(), location);
                Ok(location)
            },

            Direction::Relative { identifier, displacement, source } => {
                let (x, y) = solve_rec(directions, known, source)?;
                let (x, y): (isize, isize) = (x.try_into()?, y.try_into()?);
                let (dx, dy) = displacement;
                let (x, y) = (x + *dx, y + *dy);
                let location = (x.try_into()?, y.try_into()?);
                known.insert(identifier.clone(), location);
                Ok(location)
            },
        }
    }

    /// Solver for part 1.
    pub fn solve(input: &str) -> Location {

        let mut directions = HashMap::new();
        for line in input.trim().lines() {
            let direction = Direction::try_from(line)
                .expect("could not parse line into direction");

            let identifier = match &direction {
                Direction::Absolute { identifier, .. } => *identifier,
                Direction::Average { identifier, .. } => *identifier,
                Direction::Relative { identifier, .. } => *identifier,
            };

            directions.insert(identifier, direction);
        }

        let mut known = directions.iter()
            .filter_map(|(_, direction)| match direction {
                Direction::Absolute { identifier, location } => Some((*identifier, *location)),
                _ => None,
            }).collect();
        
        let target = &"SHOVEL";
        solve_rec(&directions, &mut known, target)
            .expect("did not compute target")
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_absolute_direction_from_str() {
            let identifier = "X";
            let (x, y) = (1,2);
            let expected = Direction::Absolute { identifier, location: (x,y) };
            let input = format!("{identifier} is at {x},{y}");
            let result = Direction::try_from(input.as_str())
                .expect("could not parse test case input to direction");

            assert_eq!(expected, result, "expected {expected:?}, found {result:?}");
        }

        #[test]
        fn test_average_direction_from_str() {
            let identifier = "X";
            let identifier_1 = "Y";
            let identifier_2 = "Z";
            let between = (identifier_1, identifier_2);
            let expected = Direction::Average { identifier, between };
            let input = format!("{identifier} is between {identifier_1} and {identifier_2}");
            let result = Direction::try_from(input.as_str())
                .expect("could not parse test case input to direction");

            assert_eq!(expected, result, "expected {expected:?}, found {result:?}");
        }

        #[test]
        fn test_relative_direction_from_str() {
            let source = "Y";
            let identifier = "X";
            let (x, y) = (-1, 2);
            let displacement = (x, y);
            let expected = Direction::Relative { identifier, displacement, source };
            let input = format!("{identifier} is {x},+{y} from {source}");
            let result = Direction::try_from(input.as_str())
                .expect("could not parse test case input to direction");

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
