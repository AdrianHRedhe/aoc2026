use std::collections::HashMap;

use aoc2026::read_input;
use tap::Pipe;

fn main() {
    let use_example_data = false;
    let input = read_input(9, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> usize {
    input
        .pipe(parse_mainboard)
        .pipe(deduce_mainboard)
        .iter()
        .map(|(position, tile)| tile_print_ms(position, tile))
        .sum()
}

type Mainboard = HashMap<Point, Tile>;

#[derive(Clone, Copy)]
enum Tile {
    Unknown,
    Obstruction,
    Trace(Trace),
}

#[derive(Clone, Copy)]
enum Trace {
    Vertical,
    Horizontal,
    BelowLeft,
    BelowRight,
    AboveLeft,
    AboveRight,
}

#[derive(Hash, PartialEq, Eq, Clone, Copy)]
struct Point {
    x: usize,
    y: usize,
}

impl Point {
    fn neighbours(self) -> [Option<Point>; 4] {
        // (0,0) is top left corner in this system
        let above = self.y.checked_sub(1).map(|y| Point { y, ..self });
        let right = self.x.checked_add(1).map(|x| Point { x, ..self });
        let below = self.y.checked_add(1).map(|y| Point { y, ..self });
        let left = self.x.checked_sub(1).map(|x| Point { x, ..self });
        [above, right, below, left]
    }
}

#[derive(Clone, Copy)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

enum Connection {
    Connected,
    Blocked,
    Undecided,
}

fn deduce_mainboard(mut mainboard: Mainboard) -> Mainboard {
    let mut to_visit: Vec<Point> = mainboard.keys().copied().collect();

    while let Some(position) = to_visit.pop() {
        if let Some(tile) = deduce_if_unknown(&position, &mainboard) {
            mainboard.insert(position, tile);
            // The only positions to re-check are neighbours of this position
            to_visit.extend(position.neighbours().into_iter().flatten());
        }
    }
    mainboard
}

fn deduce_if_unknown(position: &Point, mainboard: &Mainboard) -> Option<Tile> {
    match mainboard.get(position) {
        Some(Tile::Unknown) => deduce_tile(position, mainboard),
        None | Some(Tile::Obstruction) | Some(Tile::Trace(_)) => None,
    }
}

fn deduce_tile(position: &Point, mainboard: &Mainboard) -> Option<Tile> {
    let tile_at = |point: Option<Point>| point.and_then(|point| mainboard.get(&point));

    let [above, right, below, left] = position.neighbours();
    deduce_trace(
        // directions here are seen from the neighbour side
        connection_from(tile_at(above), Direction::Down),
        connection_from(tile_at(right), Direction::Left),
        connection_from(tile_at(below), Direction::Up),
        connection_from(tile_at(left), Direction::Right),
    )
    .map(Tile::Trace)
}

fn deduce_trace(
    above: Connection,
    right: Connection,
    below: Connection,
    left: Connection,
) -> Option<Trace> {
    use Connection::{Blocked, Connected};
    match (above, right, below, left) {
        (Connected, _, Connected, _) | (_, Blocked, _, Blocked) => Some(Trace::Vertical),
        (_, Connected, _, Connected) | (Blocked, _, Blocked, _) => Some(Trace::Horizontal),
        (Connected, Connected, _, _) | (_, _, Blocked, Blocked) => Some(Trace::AboveRight),
        (Connected, _, _, Connected) | (_, Blocked, Blocked, _) => Some(Trace::AboveLeft),
        (_, Connected, Connected, _) | (Blocked, _, _, Blocked) => Some(Trace::BelowRight),
        (_, _, Connected, Connected) | (Blocked, Blocked, _, _) => Some(Trace::BelowLeft),
        _ => None,
    }
}

fn connection_from(neighbour: Option<&Tile>, direction_from_neighbour: Direction) -> Connection {
    match neighbour {
        None => Connection::Blocked,
        Some(Tile::Obstruction) => Connection::Blocked,
        Some(Tile::Unknown) => Connection::Undecided,
        Some(Tile::Trace(trace)) => {
            if connects(*trace, direction_from_neighbour) {
                Connection::Connected
            } else {
                Connection::Blocked
            }
        }
    }
}

fn connects(trace: Trace, direction: Direction) -> bool {
    match (direction, trace) {
        (Direction::Up, Trace::Vertical | Trace::AboveLeft | Trace::AboveRight) => true,
        (Direction::Down, Trace::Vertical | Trace::BelowLeft | Trace::BelowRight) => true,
        (Direction::Left, Trace::Horizontal | Trace::AboveLeft | Trace::BelowLeft) => true,
        (Direction::Right, Trace::Horizontal | Trace::AboveRight | Trace::BelowRight) => true,
        _ => false,
    }
}

fn tile_print_ms(position: &Point, tile: &Tile) -> usize {
    match tile {
        Tile::Obstruction | Tile::Unknown => 0,
        Tile::Trace(trace) => base_trace_print_ms(trace) * position_factor(position),
    }
}

fn base_trace_print_ms(trace: &Trace) -> usize {
    match trace {
        Trace::Vertical => 2,
        Trace::Horizontal => 3,
        Trace::BelowRight => 5,
        Trace::BelowLeft => 7,
        Trace::AboveRight => 11,
        Trace::AboveLeft => 13,
    }
}

fn position_factor(position: &Point) -> usize {
    1 + position.y + position.x * 1000
}

fn parse_mainboard(input: &str) -> Mainboard {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .map(move |(x, c)| (Point { x, y }, parse_tile(c)))
        })
        .collect()
}

fn parse_tile(c: char) -> Tile {
    match c {
        '.' => Tile::Unknown,
        '#' => Tile::Obstruction,
        trace => Tile::Trace(parse_trace(trace)),
    }
}

fn parse_trace(c: char) -> Trace {
    match c {
        '|' => Trace::Vertical,
        '-' => Trace::Horizontal,
        'F' => Trace::BelowRight,
        '7' => Trace::BelowLeft,
        'L' => Trace::AboveRight,
        'J' => Trace::AboveLeft,
        _ => panic!("Illegal character {c}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(9, use_example_data);
        assert_eq!(part1(&example), 1853455);
    }
}
