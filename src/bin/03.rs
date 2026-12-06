use std::collections::HashSet;
use std::ops::{Add, Sub};

use aoc2026::read_input;

fn main() {
    let use_example_data = false;
    let input = read_input(3, use_example_data);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> usize {
    let points = parse_points(input);
    points
        .iter()
        .map(|top_left| count_top_left_corner_points(top_left, &points))
        .sum()
}

fn part2(input: &str) -> usize {
    let points = parse_points(input);
    let point_set: HashSet<Point> = points.iter().copied().collect();
    unique_pairs(&points)
        .map(|(a, b)| count_squares_on_edge(a, b, &point_set))
        .sum::<usize>()
        // Every square is found once from each of its 4 edges, so divide to count it once.
        / EDGES_PER_SQUARE
}

const EDGES_PER_SQUARE: usize = 4;

#[derive(PartialEq, Clone, Copy, Eq, Hash)]
struct Point {
    x: i32,
    y: i32,
}

impl Add for Point {
    type Output = Point;
    fn add(self, o: Point) -> Point {
        Point {
            x: self.x + o.x,
            y: self.y + o.y,
        }
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, o: Point) -> Point {
        Point {
            x: self.x - o.x,
            y: self.y - o.y,
        }
    }
}

impl Point {
    fn rotated_90(self) -> Point {
        Point {
            x: -self.y,
            y: self.x,
        }
    }
}

fn count_top_left_corner_points(top_left: &Point, points: &[Point]) -> usize {
    let is_top_right = |candidate: &Point| top_left.y == candidate.y && top_left.x < candidate.x;
    points
        .iter()
        .filter(|p| is_top_right(p))
        .filter(|top_right| {
            let side_length = top_right.x - top_left.x;
            let bottom_left = Point {
                x: top_left.x,
                y: top_left.y + side_length,
            };
            let bottom_right = Point {
                x: top_right.x,
                y: top_left.y + side_length,
            };
            points.contains(&bottom_left) && points.contains(&bottom_right)
        })
        .count()
}

fn count_squares_on_edge(a: Point, b: Point, points: &HashSet<Point>) -> usize {
    let offset = (b - a).rotated_90(); // Rotate the offset vector by 90 degrees
    let has_square = |c: Point, d: Point| points.contains(&c) && points.contains(&d);
    usize::from(has_square(a + offset, b + offset))
        + usize::from(has_square(a - offset, b - offset))
}

fn unique_pairs(points: &[Point]) -> impl Iterator<Item = (Point, Point)> + '_ {
    points
        .iter()
        .enumerate()
        .flat_map(move |(i, &a)| points[i + 1..].iter().map(move |&b| (a, b)))
}

fn parse_points(input: &str) -> Vec<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars().enumerate().filter_map(move |(x, c)| {
                (c == '#').then_some(Point {
                    x: x as i32,
                    y: y as i32,
                })
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aoc2026::read_input_file;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(3, use_example_data);
        assert_eq!(part1(&example), 2);
    }
    #[test]
    fn part2_example() {
        let example = read_input_file("03_test2.txt");
        assert_eq!(part2(&example), 5);
    }
}
