use std::cmp::Ordering;

use aoc2026::read_input;

fn main() {
    let use_example_data = false;
    let input = read_input(2, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> u32 {
    input
        .chars()
        .filter_map(parse_waypoint)
        .fold(START_POSITION, move_to_next_waypoint)
        - START_POSITION
}

const START_POSITION: u32 = 1;
const WAYPOINT_COUNT: u32 = 6;

enum Waypoint {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

fn move_to_next_waypoint(position: u32, next: Waypoint) -> u32 {
    let current = position % WAYPOINT_COUNT;
    position + steps_between_waypoints(current, next as u32)
}

fn steps_between_waypoints(current: u32, next: u32) -> u32 {
    match current.cmp(&next) {
        Ordering::Less => next - current,
        Ordering::Equal | Ordering::Greater => next + WAYPOINT_COUNT - current,
    }
}

fn parse_waypoint(c: char) -> Option<Waypoint> {
    match c {
        'r' => Some(Waypoint::Red),
        'o' => Some(Waypoint::Orange),
        'y' => Some(Waypoint::Yellow),
        'g' => Some(Waypoint::Green),
        'b' => Some(Waypoint::Blue),
        'v' => Some(Waypoint::Violet),
        '\n' => None,
        _ => panic!("Needs to be one of the {WAYPOINT_COUNT} waypoint colors was {c:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(2, use_example_data);
        assert_eq!(part1(&example), 16);
    }
}
