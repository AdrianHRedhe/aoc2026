use std::cmp::Ordering;
use std::collections::HashMap;

use aoc2026::read_input;

fn main() {
    let use_example_data = false;
    let input = read_input(2, use_example_data);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u32 {
    input
        .chars()
        .filter_map(parse_waypoint)
        .fold(START_POSITION, next_position)
        - START_POSITION
}

fn part2(input: &str) -> u32 {
    maximum_steps(input.chars().filter_map(parse_waypoint).collect())
}

const START_POSITION: u32 = 1;
const WAYPOINT_COUNT: u32 = 6;

#[derive(Debug, Clone, Eq, Hash, PartialEq, Copy)]
enum Waypoint {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

type CountPerWaypoint = HashMap<Waypoint, usize>;

fn postion_after_several(position: u32, next: Waypoint, count: &usize) -> u32 {
    match count {
        0 => position,
        count => position + steps_to_next_waypoint(position, next) + 6 * (*count as u32 - 1),
    }
}

fn next_position(position: u32, next: Waypoint) -> u32 {
    position + steps_to_next_waypoint(position, next)
}

fn steps_to_next_waypoint(position: u32, next: Waypoint) -> u32 {
    steps_to_next(position % WAYPOINT_COUNT, next as u32)
}

fn steps_to_next(current: u32, next: u32) -> u32 {
    match current.cmp(&next) {
        Ordering::Less => next - current,
        Ordering::Equal | Ordering::Greater => next + WAYPOINT_COUNT - current,
    }
}

fn maximum_steps(waypoints: Vec<Waypoint>) -> u32 {
    let waypoint_counts = count_waypoints(waypoints);
    let best_order = [
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ];
    best_order
        .into_iter()
        .map(|waypoint| (waypoint, waypoint_counts.get(&waypoint).unwrap_or(&0)))
        .fold(START_POSITION, |position, (waypoint, count)| {
            postion_after_several(position, waypoint, count)
        })
        - START_POSITION
}

fn count_waypoints(waypoints: impl IntoIterator<Item = Waypoint>) -> CountPerWaypoint {
    waypoints
        .into_iter()
        .fold(CountPerWaypoint::new(), |mut counts, waypoint| {
            *counts.entry(waypoint).or_default() += 1;
            counts
        })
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

    #[test]
    fn part2_example() {
        let use_example_data = true;
        let example = read_input(2, use_example_data);
        assert_eq!(part2(&example), 32);
    }
}
