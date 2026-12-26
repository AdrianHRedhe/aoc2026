use aoc2026::read_input;
use tap::Pipe;

const PART2_OFFSET: usize = 100_000_000_000_000;

fn main() {
    let use_example_data = false;
    let input = read_input(8, use_example_data);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> String {
    let instruction = input.lines().map(parse_line).pipe(parse_into_instruction);
    password_by_simulation(&instruction)
}

fn part2(input: &str) -> String {
    let instruction = input.lines().map(parse_line).pipe(parse_into_instruction);
    let updated = Instruction {
        start: instruction.start + PART2_OFFSET,
        ..instruction
    };
    password_by_tracing(&updated)
}

#[derive(Clone)]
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

fn password_by_simulation(instruction: &Instruction) -> String {
    let full = grow_until_size(&instruction.seed, instruction.start + instruction.length);
    full.chars()
        .skip(instruction.start - 1) // start is 1 based index so we turn it back into 0 based
        .take(instruction.length)
        .collect()
}

fn grow_until_size(input: &str, size: usize) -> String {
    fn go(input: String, size: usize, iteration: usize) -> String {
        if input.len() >= size {
            input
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

fn password_by_tracing(instruction: &Instruction) -> String {
    let seed_as_vec: Vec<char> = instruction.seed.chars().collect();
    let zero_indexed_start = instruction.start - 1; // 1-based to 0-based
    (zero_indexed_start..zero_indexed_start + instruction.length)
        .map(|position| char_at(&seed_as_vec, position))
        .collect()
}

fn char_at(seed: &[char], position: usize) -> char {
    if position < seed.len() {
        seed[position]
    } else {
        char_at(seed, ancestor_position(seed.len(), position))
    }
}

fn ancestor_position(seed_len: usize, position: usize) -> usize {
    let iteration = iteration_that_appended_position(seed_len, position);
    let append_start = len_after(seed_len, iteration - 1);
    let offset = position - append_start;

    let copy_start = iteration - 1;
    let reversed_offset = iteration - 1 - offset;

    copy_start + reversed_offset
}

fn iteration_that_appended_position(seed_len: usize, position: usize) -> usize {
    (1..position)
        .find(|&iteration| position < len_after(seed_len, iteration))
        .expect("Iterations grow slower than the string used for the password")
}

fn len_after(seed_len: usize, iteration: usize) -> usize {
    fn appended_after(iteration: usize) -> usize {
        iteration * (iteration + 1) / 2
    }
    seed_len + appended_after(iteration)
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

    #[test]
    fn part2_example() {
        let use_example_data = true;
        let example = read_input(8, use_example_data);
        assert_eq!(part2(&example), "edebcaac");
    }

    #[test]
    fn tracing_matches_simulation() {
        let use_example_data = true;
        let example = read_input(8, use_example_data);
        let example_instruction = example.lines().map(parse_line).pipe(parse_into_instruction);
        for start in 1..2000 {
            let probe = Instruction {
                start,
                ..example_instruction.clone()
            };
            assert_eq!(password_by_tracing(&probe), password_by_simulation(&probe));
        }
    }
}
