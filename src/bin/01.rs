use aoc2026::read_input;
use std::cmp::Reverse;
use std::collections::HashMap;

type CountPerNumber = HashMap<u32, usize>;

fn main() {
    let use_example_data = false;
    let input = read_input(1, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> u32 {
    let mut count_per_number: Vec<_> = count_numbers(input.lines().map(parse_number))
        .into_iter()
        .collect();
    count_per_number.sort_unstable_by_key(|&(_number, count)| Reverse(count));
    count_per_number
        .into_iter()
        .take(3)
        .map(|(number, _count)| number)
        .product()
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
}
