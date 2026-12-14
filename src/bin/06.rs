use std::collections::{HashMap, HashSet};

use aoc2026::read_input;
use tap::Pipe;

fn main() {
    let use_example_data = false;
    let input = read_input(6, use_example_data);
    println!("Part 1: {}", part1(&input));
    let (x, y) = part2(&input, &ANCHORS, TARGET_LIGHT);
    println!("Part 2: {x},{y}");
}

fn part1(input: &str) -> u32 {
    let grid = parse_grid(input);
    grid.lights[grid.lights.len() / 2]
}

fn part2(input: &str, anchors: &Anchors, target_light: u32) -> Point {
    let grid = parse_grid(input);
    let offset_from_light1 =
        |light| offset_between(grid.coordinate_of(1), grid.coordinate_of(light));

    let correct_orientation =
        find_orientation(offset_from_light1(2), offset_from_light1(3), anchors);

    offset_from_light1(target_light)
        .pipe(correct_orientation)
        .pipe(|oriented_offset| add_offset(anchors.light1, oriented_offset))
}

const ANCHORS: Anchors = Anchors {
    light1: (47, 30),
    light2: (29, 59),
    light3: (56, 35),
};
const TARGET_LIGHT: u32 = 2026;

type NeighboursPerNode = HashMap<u32, Vec<u32>>;
type Layout = Vec<u32>;
type Point = (i32, i32);
type Orientation = fn(Point) -> Point;

struct WireInstruction {
    from: u32,
    to: Vec<u32>,
}

#[derive(Clone)]
struct Anchors {
    light1: Point,
    light2: Point,
    light3: Point,
}

struct Grid {
    lights: Layout,
    side: usize,
}

impl Grid {
    fn coordinate_of(&self, light: u32) -> Point {
        let index = self
            .lights
            .iter()
            .position(|&id| id == light)
            .unwrap_or_else(|| panic!("light {light} should be in the grid"));
        ((index % self.side) as i32, (index / self.side) as i32)
    }
}

fn parse_grid(input: &str) -> Grid {
    input
        .lines()
        .map(parse_instructions)
        .pipe(to_neighbours_per_node)
        .pipe(build_grid)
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

fn build_grid(neighbours_per_node: NeighboursPerNode) -> Grid {
    let first_row = build_first_row(&neighbours_per_node);
    build_all_other_rows(first_row, &neighbours_per_node)
}

fn build_first_row(neighbours_per_node: &NeighboursPerNode) -> Layout {
    let is_corner = |node: &u32| neighbours_per_node[node].len() == 2;

    let first_corner = neighbours_per_node
        .keys()
        .copied()
        .find(is_corner)
        .expect("a square grid has four corners");

    let mut first_row = vec![first_corner];
    let mut seen = HashSet::from([first_corner]);
    loop {
        let current = *first_row
            .last()
            .expect("first row starts with the first corner");
        let next = next_along_edge(current, &seen, neighbours_per_node);
        first_row.push(next);
        seen.insert(next);
        if is_corner(&next) {
            break;
        }
    }
    first_row
}

fn next_along_edge(
    current: u32,
    seen: &HashSet<u32>,
    neighbours_per_node: &NeighboursPerNode,
) -> u32 {
    let not_seen = |neighbour: &u32| !seen.contains(neighbour);
    let on_edge = |neighbour: &u32| neighbours_per_node[neighbour].len() < 4;
    neighbours_per_node[&current]
        .iter()
        .copied()
        .filter(not_seen)
        .find(on_edge)
        .expect("there should be one unseen neighbour on the edge")
}

fn build_all_other_rows(first_row: Layout, neighbours_per_node: &NeighboursPerNode) -> Grid {
    let side = first_row.len();
    let mut seen: HashSet<u32> = first_row.iter().copied().collect();
    let mut lights = first_row;
    for index in side..side * side {
        let above = lights[index - side];
        let below = light_below(above, &seen, neighbours_per_node);
        seen.insert(below);
        lights.push(below);
    }
    Grid { lights, side }
}

fn light_below(above: u32, seen: &HashSet<u32>, neighbours_per_node: &NeighboursPerNode) -> u32 {
    neighbours_per_node[&above]
        .iter()
        .copied()
        .find(|neighbour| !seen.contains(neighbour))
        .expect("the light above has exactly one unseen neighbour")
}

const ROTATIONS_AND_MIRRORS: [Orientation; 8] = [
    // Rotations
    |(x, y)| (x, y),
    |(x, y)| (-y, x),
    |(x, y)| (-x, -y),
    |(x, y)| (y, -x),
    // Mirrors of rotations
    |(x, y)| (-x, y),
    |(x, y)| (-y, -x),
    |(x, y)| (x, -y),
    |(x, y)| (y, x),
];

fn find_orientation(
    offset_to_light2: Point,
    offset_to_light3: Point,
    anchors: &Anchors,
) -> Orientation {
    let anchor_offset_to_light2 = offset_between(anchors.light1, anchors.light2);
    let anchor_offset_to_light3 = offset_between(anchors.light1, anchors.light3);
    ROTATIONS_AND_MIRRORS
        .into_iter()
        .find(|orientation| {
            orientation(offset_to_light2) == anchor_offset_to_light2
                && orientation(offset_to_light3) == anchor_offset_to_light3
        })
        .expect("one orientation should match the offsets of the anchors")
}

fn offset_between((from_x, from_y): Point, (to_x, to_y): Point) -> Point {
    (to_x - from_x, to_y - from_y)
}

fn add_offset((x, y): Point, (dx, dy): Point) -> Point {
    (x + dx, y + dy)
}

fn parse_instructions(line: &str) -> WireInstruction {
    let (from, to) = line
        .split_once('-')
        .expect("instructions separate from and to with a -");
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
        .expect("should be able to be cast to u32")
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

    #[test]
    fn part2_example() {
        let use_example_data = true;
        let example = read_input(6, use_example_data);
        let example_anchors = Anchors {
            light1: (11, 20),
            light2: (10, 22),
            light3: (12, 20),
        };
        assert_eq!(part2(&example, &example_anchors, 7), (12, 22));
    }
}
