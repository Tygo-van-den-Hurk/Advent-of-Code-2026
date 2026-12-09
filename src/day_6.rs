//! # Advent of Code: Day 6
//! 
//! Visibility from the storms is so bad that you don't even notice the
//! towering control tower until you're almost right next to it. Although
//! there haven't been any planes in or out recently, an entire delivery of
//! pixie dust is still here from one of the last planes that made it in. Since
//! it's not a very safe substance to handle, the Elves shoo you away while
//! they transfer it to the train.
//! 
//! Because no planes are flying, the airfield staff are taking this
//! opportunity to install a completely new airfield lighting system. The
//! lighting system is a large, square grid of lights; each light is connected
//! to the orthogonally (not diagonally) adjacent lights by wires.
//! 
//! There's just one problem: the lighting system is currently all tangled up,
//! and the Elves are having trouble untangling it. Fortunately, it comes with
//! an instruction manual (your puzzle input) which describes which lights are
//! connected to which other lights.
//! 
//! For example, suppose you had the following instruction manual:
//! 
//! ```Txt
//! 7-8
//! 6-9,8
//! 1-4,6
//! 5-7,6,2
//! 9-2,4
//! 3-1
//! 8-3
//! ```
//! 
//! Each line of text contains the ID of a light, a dash, and then a
//! comma-separated list of other light IDs that the first light is connected
//! to. So, the line 7-8 means "light 7 is connected to light 8", while the
//! line 5-7,6,2 means "light 5 is connected to light 7, light 6, and light 2"
//! (but says nothing about whether lights 7, 6, or 2 are connected with each
//! other). Connections aren't directional; 1-2 means the same thing as 2-1.
//! 
//! Visually, the above example unfolds into the following shape:
//! 
//! ```Txt
//! 4--9--2
//! |  |  |
//! 1--6--5
//! |  |  |
//! 3--8--7
//! ```
//! 
//! To begin, the Elves would like to know the ID of the light which is exactly
//! in the middle of the grid. In the above example, the ID of the light in the
//! middle of the grid is 6.
//! 
//! Analyze the wire connections described in the instruction manual. What is
//! the ID of the light which is exactly in the middle of the grid?
//! 

/// The input for this days puzzle.
pub const INPUT: &'static str = include_str!("../data/day-6.txt");

use crate::prelude::*;
crate::day! { day6 }

/// Module for the solver for part 1.
pub mod part_1 {
    use super::*;
    
    /// A light in the grid.
    pub type Node = usize;

    /// The network of lights.
    pub type Graph = HashMap<Node, HashSet<Node>>;

    pub fn to_map<'a>(iter: impl Iterator<Item = &'a str>) -> Graph {
        iter.fold(HashMap::new(), |mut map, entry| {
            
            let (id, list) = entry.trim()
                .split_once('-')
                .expect("no dash in entry");

            let id = id.parse()
                .expect("id is not a number");

            let list = list.split(',').map(|num| {
                num.parse::<usize>().expect("not a number")
            });
            
            map.entry(id)
                .or_default()
                .extend(list.clone());
            
            for num in list {
                map.entry(num)
                .or_default()
                .extend([id]);
            }

            map
        })
    }


    pub fn compute_distances(
        graph: &Graph,
        start: Node
    ) -> HashMap<Node, usize> {
        let mut distances = HashMap::new();
        let mut queue = VecDeque::new();

        distances.insert(start, 0);
        queue.push_back(start);

        while let Some(current) = queue.pop_front() {
            let distance = distances[&current];

            if let Some(neighbors) = graph.get(&current) {
                for &neighbor in neighbors {
                    if !distances.contains_key(&neighbor) {
                        distances.insert(neighbor, distance + 1);
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        distances
    }

    /// Solver for part 1.vc 
    pub fn solve(input: &str) -> usize {
        let map = to_map(input.trim().lines());
        
        let mut corners = Vec::new();
        for (id, connections) in &map {
            if connections.len() == 2 {
                corners.push(id);
            }
        }

        let amount = corners.len();
        assert_eq!(amount, 4, "expected 4 corners, found {amount}");

        let mut distances = HashMap::new();
        for corner in &corners {
            let computed = compute_distances(&map, **corner);
            for (destination, distance) in computed {
                let key = (corner, destination);
                distances.insert(key, distance);
            }
        }

        let mut min_distance = usize::MAX;
        let mut min_node = usize::MAX;
        for (node, _) in &map {
            let mut total = 0;
            for corner in &corners {
                let distance = distances[&(corner, *node)];
                total += distance * distance;
            }

            if total < min_distance {
                min_distance = total;
                min_node = *node;
            }
        }

        min_node
    }

    
    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_solve() {
            let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3";
            let result = part_1::solve(input);
            let expected = 6;
            assert_eq!(
                expected,
                result, 
                "expected {expected}, found {result}"
            );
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
