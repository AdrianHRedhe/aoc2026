use std::collections::HashMap;

use aoc2026::read_input;

fn main() {
    let use_example_data = false;
    let input = read_input(7, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> String {
    let name_to_position: NameToPosition = input.lines().map(parse_line).collect();
    let shovel_point = find_shovel(&name_to_position);
    format!("{},{}", shovel_point.x, shovel_point.y)
}

type NameToPosition = HashMap<String, Position>;
type LocationDescription = (String, Position);

enum Position {
    Between(String, String),
    At(Point),
    Offset { from: String, delta: Point },
}

#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

fn find_shovel(name_to_position: &NameToPosition) -> Point {
    resolve("SHOVEL", name_to_position)
}

fn resolve(name: &str, name_to_position: &NameToPosition) -> Point {
    match &name_to_position[name] {
        Position::At(point) => *point,
        Position::Offset { from, delta } => add_points(*delta, resolve(from, name_to_position)),
        Position::Between(a, b) => {
            between_points(resolve(a, name_to_position), resolve(b, name_to_position))
        }
    }
}

fn add_points(a: Point, b: Point) -> Point {
    Point {
        x: a.x + b.x,
        y: a.y + b.y,
    }
}

fn between_points(a: Point, b: Point) -> Point {
    Point {
        x: (a.x + b.x) / 2,
        y: (a.y + b.y) / 2,
    }
}

fn parse_line(line: &str) -> LocationDescription {
    let words: Vec<&str> = line.split_whitespace().collect();
    match words.as_slice() {
        [name, "is", "at", coords] => parse_at(name, coords),
        [name, "is", delta, "from", from] => parse_offset(name, from, delta),
        [name, "is", "between", a, "and", b] => parse_between(name, a, b),
        _ => panic!("Should be a parseable object. Was {line}"),
    }
}

fn parse_at(name: &str, at: &str) -> LocationDescription {
    (name.to_string(), Position::At(parse_point(at)))
}

fn parse_offset(name: &str, from: &str, delta: &str) -> LocationDescription {
    (
        name.to_string(),
        Position::Offset {
            from: from.to_string(),
            delta: parse_point(delta),
        },
    )
}

fn parse_between(name: &str, a: &str, b: &str) -> LocationDescription {
    (
        name.to_string(),
        Position::Between(a.to_string(), b.to_string()),
    )
}

fn parse_point(coords: &str) -> Point {
    let (x, y) = coords
        .split_once(',')
        .unwrap_or_else(|| panic!("expected 'x,y', got: {coords}"));
    Point {
        x: x.parse().unwrap(),
        y: y.parse().unwrap(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(7, use_example_data);
        assert_eq!(part1(&example), "10185,13797");
    }
}
