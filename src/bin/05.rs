use aoc2026::read_input;
use std::collections::HashSet;

fn main() {
    let use_example_data = false;
    let input = read_input(5, use_example_data);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> u32 {
    let starting_state = HashSet::from([0]);
    can_be_reached_in_several_rounds(starting_state, &parse_microwave(input), 3)
        .into_iter()
        .sum()
}

fn part2(input: &str) -> u32 {
    let starting_state = HashSet::from([0]);
    all_that_can_be_safely_reached(starting_state, &parse_microwave(input))
        .into_iter()
        .sum()
}

type Microwave = Vec<MicrowaveButton>;

#[derive(Clone)]
enum MicrowaveButton {
    Multiply(u32),
    Divide(u32),
    Replace(u32, u32),
    Append(u32),
    Backspace,
    Octal,
}

fn all_that_can_be_safely_reached(inputs: HashSet<u32>, microwave: &Microwave) -> HashSet<u32> {
    let outputs: HashSet<u32> = inputs
        .iter()
        .flat_map(|&input| can_be_reached_in_1_round(input, microwave.clone()))
        .collect();
    if outputs.len() == inputs.len() {
        inputs
    } else {
        all_that_can_be_safely_reached(outputs.clone(), microwave)
    }
}

fn can_be_reached_in_several_rounds(
    inputs: HashSet<u32>,
    microwave: &Microwave,
    n_rounds_left: u32,
) -> HashSet<u32> {
    if n_rounds_left == 0 {
        inputs
    } else {
        let outputs: HashSet<u32> = inputs
            .iter()
            .flat_map(|&input| can_be_reached_in_1_round(input, microwave.clone()))
            .collect();
        can_be_reached_in_several_rounds(outputs.clone(), microwave, n_rounds_left - 1)
    }
}

fn can_be_reached_in_1_round(state: u32, microwave: Microwave) -> HashSet<u32> {
    microwave
        .iter()
        .map(|button| press_safe(button.clone(), state))
        .collect()
}

fn press_safe(button: MicrowaveButton, state: u32) -> u32 {
    let updated_value = press(button, state);
    if updated_value < 10000 {
        updated_value
    } else {
        state
    }
}

fn press(button: MicrowaveButton, state: u32) -> u32 {
    match (button, state) {
        (MicrowaveButton::Multiply(factor), _) => state * factor,
        (MicrowaveButton::Divide(divisor), _) => state / divisor,
        (MicrowaveButton::Octal, _) => to_octal_representation(state),
        (MicrowaveButton::Replace(_, to), 0) => to,
        (MicrowaveButton::Replace(from, to), _) => replace_numbers(state, from, to),
        (MicrowaveButton::Append(suffix_number), 0) => suffix_number,
        (MicrowaveButton::Append(suffix_number), _) => append(state, suffix_number),
        (MicrowaveButton::Backspace, 0) => 0,
        (MicrowaveButton::Backspace, _) => backspace(state),
    }
}

fn digits(number: u32) -> Vec<u32> {
    number
        .to_string()
        .chars()
        .filter_map(|c| c.to_digit(10))
        .collect()
}

fn from_digits(digits: Vec<u32>) -> u32 {
    digits
        .into_iter()
        .fold(0, |number, digit| number * 10 + digit)
}

fn to_octal_representation(state: u32) -> u32 {
    match (state / 8, state % 8) {
        (0, 0) => 0,
        (0, remainder) => remainder,
        (dividend, remainder) => remainder + 10 * to_octal_representation(dividend),
    }
}

fn replace_numbers(state: u32, from: u32, to: u32) -> u32 {
    let replaced = digits(state)
        .into_iter()
        .map(|digit| if digit == from { to } else { digit })
        .collect();
    from_digits(replaced)
}

fn append(state: u32, suffix_number: u32) -> u32 {
    state * 10 + suffix_number
}

fn backspace(state: u32) -> u32 {
    let text = state.to_string();
    match text.len() {
        1 => 0,
        size @ _ => text[0..size - 1]
            .parse()
            .expect("Numeric turned to string should still be numeric"),
    }
}

fn parse_microwave(input: &str) -> Microwave {
    input
        .split_whitespace()
        .map(|button_string| button_string.trim_matches(['[', ']']))
        .map(parse_button)
        .collect()
}

fn parse_button(button_string: &str) -> MicrowaveButton {
    match button_string {
        "bksp" => MicrowaveButton::Backspace,
        "oct" => MicrowaveButton::Octal,
        _ => parse_numeric_button(button_string),
    }
}

fn parse_numeric_button(label: &str) -> MicrowaveButton {
    if let Some(factor) = label.strip_prefix('*') {
        MicrowaveButton::Multiply(parse_number(factor))
    } else if let Some(divisor) = label.strip_prefix('/') {
        MicrowaveButton::Divide(parse_number(divisor))
    } else if let Some((from, to)) = label.split_once("->") {
        MicrowaveButton::Replace(parse_number(from), parse_number(to))
    } else {
        MicrowaveButton::Append(parse_number(label))
    }
}

fn parse_number(text: &str) -> u32 {
    text.parse()
        .expect("expected {text:?} could be cast into u32 but it could not")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(5, use_example_data);
        assert_eq!(part1(&example), 4268);
    }

    #[test]
    fn part2_example() {
        let use_example_data = true;
        let example = read_input(5, use_example_data);
        assert_eq!(part2(&example), 35332647);
    }
}
