use std::collections::HashMap;

use aoc2026::read_input;
use tap::Pipe;

fn main() {
    let use_example_data = false;
    let input = read_input(6, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(parse_instructions)
        .pipe(to_neighbours_per_node)
        .pipe(middlepoint)
}

type NeighboursPerNode = HashMap<u32, Vec<u32>>;

#[derive(Debug)]
struct WireInstruction {
    from: u32,
    to: Vec<u32>,
}

fn to_neighbours_per_node(
    instructions: impl Iterator<Item = WireInstruction>,
) -> NeighboursPerNode {
    fn pairs_in_both_directions(instruction: WireInstruction) -> impl Iterator<Item = (u32, u32)> {
        instruction
            .to
            .into_iter()
            .flat_map(move |to| [(instruction.from, to), (to, instruction.from)])
    }
    fn add_pair(
        mut neighbours_per_node: NeighboursPerNode,
        (node, neighbour): (u32, u32),
    ) -> NeighboursPerNode {
        neighbours_per_node.entry(node).or_default().push(neighbour);
        neighbours_per_node
    }
    instructions
        .flat_map(pairs_in_both_directions)
        .fold(NeighboursPerNode::new(), add_pair)
}

fn middlepoint(mut neighbours_per_node: NeighboursPerNode) -> u32 {
    while neighbours_per_node.len() > 1 {
        neighbours_per_node = peel_outer_ring(neighbours_per_node)
    }
    *neighbours_per_node
        .keys()
        .next()
        .expect("grid with sides of an odd length should have a middlepoint")
}

fn peel_outer_ring(neighbours_per_node: NeighboursPerNode) -> NeighboursPerNode {
    let outer_ring: Vec<u32> = neighbours_per_node
        .iter()
        .filter_map(|(&node, neighbours)| match neighbours.len() {
            4 => None,
            _ => Some(node),
        })
        .collect();
    assert!(
        !outer_ring.is_empty(),
        "No outer ring so there is not grid or map is empty"
    );
    neighbours_per_node
        .into_iter()
        .filter(|(node, _)| !outer_ring.contains(node))
        .map(|(node, neighbours)| {
            (
                node,
                remove_neighbours_from_outer_ring(neighbours, &outer_ring),
            )
        })
        .collect()
}

fn remove_neighbours_from_outer_ring(neighbours: Vec<u32>, outer_ring: &[u32]) -> Vec<u32> {
    neighbours
        .into_iter()
        .filter(|neighbour| !outer_ring.contains(neighbour))
        .collect()
}

fn parse_instructions(line: &str) -> WireInstruction {
    let (from, to) = line
        .split_once('-')
        .expect("Instructions separates from and to with a -");
    WireInstruction {
        from: parse_number(from),
        to: parse_numbers(to),
    }
}

fn parse_numbers(numbers_text: &str) -> Vec<u32> {
    numbers_text.split(',').map(parse_number).collect()
}

fn parse_number(number_text: &str) -> u32 {
    number_text
        .parse()
        .expect("Should be able to be cast to u32")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(6, use_example_data);
        assert_eq!(part1(&example), 6);
    }
}
