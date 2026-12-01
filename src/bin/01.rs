use aoc2026::read_input;
use std::collections::HashMap;

type CountPerNumber = HashMap<u32, usize>;

fn main() {
    let use_example_data = false;
    let input = read_input(1, use_example_data);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u32 {
    numbers_by_ascending_count(input)
        .into_iter()
        .rev()
        .take(3)
        .product()
}

fn part2(input: &str) -> u32 {
    numbers_by_ascending_count(input)
        .into_iter()
        .take(3)
        .product()
}

fn numbers_by_ascending_count(input: &str) -> Vec<u32> {
    let mut number_count_pairs: Vec<_> = count_numbers(input.lines().map(parse_number))
        .into_iter()
        .collect();
    number_count_pairs.sort_unstable_by_key(|&(_number, count)| count);
    number_count_pairs
        .into_iter()
        .map(|(number, _count)| number)
        .collect()
}

fn count_numbers(numbers: impl IntoIterator<Item = u32>) -> CountPerNumber {
    numbers
        .into_iter()
        .fold(CountPerNumber::new(), |mut counter, number| {
            *counter.entry(number).or_default() += 1;
            counter
        })
}

fn parse_number(line: &str) -> u32 {
    line.parse().expect("Every line should be a number")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(1, use_example_data);
        assert_eq!(part1(&example), 186276);
    }

    #[test]
    fn part2_example() {
        let use_example_data = true;
        let example = read_input(1, use_example_data);
        assert_eq!(part2(&example), 193050);
    }
}
