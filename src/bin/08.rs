use aoc2026::read_input;
use tap::Pipe;

fn main() {
    let use_example_data = false;
    let input = read_input(8, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> String {
    let instruction = input.lines().map(parse_line).pipe(parse_into_instruction);
    calculate_password(&instruction)
}

struct Instruction {
    seed: String,
    start: usize,
    length: usize,
}

enum InstructionLine {
    Seed(String),
    PasswordStart(usize),
    PasswordLength(usize),
}

fn calculate_password(instruction: &Instruction) -> String {
    let full = grow_until_size(&instruction.seed, instruction.start + instruction.length);
    full.chars()
        .skip(instruction.start - 1) // start is 1 based index so we turn it back into 0 based
        .take(instruction.length)
        .collect()
}

fn grow_until_size(input: &str, size: usize) -> String {
    fn go(input: String, size: usize, iteration: usize) -> String {
        if input.len() >= size {
            input.to_string()
        } else {
            go(grow(input, iteration), size, iteration + 1)
        }
    }
    go(input.to_string(), size, 1)
}

fn grow(initial: String, iteration: usize) -> String {
    let additional: Vec<char> = initial
        .chars()
        .skip(iteration - 1)
        .take(iteration)
        .collect();
    initial
        .chars()
        .chain(additional.into_iter().rev())
        .collect()
}

fn parse_into_instruction(lines: impl Iterator<Item = InstructionLine>) -> Instruction {
    let (seed, start, length) =
        lines.fold(
            (None, None, None),
            |(seed, start, length), line| match line {
                InstructionLine::Seed(value) => (Some(value), start, length),
                InstructionLine::PasswordStart(value) => (seed, Some(value), length),
                InstructionLine::PasswordLength(value) => (seed, start, Some(value)),
            },
        );
    Instruction {
        seed: seed.expect("input should contain a Seed line"),
        start: start.expect("input should contain a Password start line"),
        length: length.expect("input should contain a Password length line"),
    }
}

fn parse_line(line: &str) -> InstructionLine {
    match line.split_once(": ") {
        Some(("Seed", seed)) => InstructionLine::Seed(seed.to_string()),
        Some(("Password start", n)) => InstructionLine::PasswordStart(parse_number(n)),
        Some(("Password length", n)) => InstructionLine::PasswordLength(parse_number(n)),
        _ => panic!("unexpected line: {line}"),
    }
}

fn parse_number(text: &str) -> usize {
    text.parse()
        .expect("Should be able to be turned into number")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(8, use_example_data);
        assert_eq!(part1(&example), "dceacbed");
    }
}
