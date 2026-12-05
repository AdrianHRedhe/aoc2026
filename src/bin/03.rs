use aoc2026::read_input;

fn main() {
    let use_example_data = false;
    let input = read_input(3, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> usize {
    let points = parse_points(input);
    points
        .iter()
        .map(|top_left| count_top_left_corner_points(top_left, &points))
        .sum()
}

#[derive(Debug, PartialEq)]
struct Point {
    x: usize,
    y: usize,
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

fn parse_points(input: &str) -> Vec<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter_map(move |(x, c)| (c == '#').then_some(Point { x, y }))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(3, use_example_data);
        assert_eq!(part1(&example), 2);
    }
}
