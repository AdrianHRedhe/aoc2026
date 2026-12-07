use aoc2026::read_input;

fn main() {
    let use_example_data = false;
    let input = read_input(4, use_example_data);
    println!("Part 1: {}", part1(&input));
}

fn part1(input: &str) -> usize {
    parse_barcodes(input)
        .iter()
        .map(shortest_valid_instruction_length)
        .sum()
}

type Barcode = Vec<Color>;

#[derive(Debug, PartialEq, Clone, Eq, Hash, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

impl Color {
    const KNOWN: [Color; 6] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Blue,
        Color::Violet,
    ];
    fn is_compatible_with(self, other: Color) -> bool {
        self == Color::Unknown || other == Color::Unknown || self == other
    }
}

fn shortest_valid_instruction_length(barcode: &Barcode) -> usize {
    (1..=barcode.len())
        .find(|&length| {
            let instruction = &barcode[..length];
            has_any_valid_instruction(barcode, instruction)
        })
        .expect("the whole barcode is always a valid instruction")
}

fn has_any_valid_instruction(barcode: &Barcode, instruction: &[Color]) -> bool {
    let all_deterministic_instructions = get_deterministic_instructions(instruction);
    all_deterministic_instructions
        .iter()
        .any(|instruction| is_valid_instruction(barcode, instruction))
}

fn is_valid_instruction(barcode: &Barcode, instruction: &[Color]) -> bool {
    let repeated_instruction = instruction.iter().cycle().take(barcode.len());
    barcode
        .iter()
        .zip(repeated_instruction)
        .all(|(&barcode_color, &instruction_color)| {
            barcode_color.is_compatible_with(instruction_color)
        })
}

/// get all possible instruction
fn get_deterministic_instructions(instruction: &[Color]) -> Vec<Barcode> {
    match instruction
        .iter()
        .position(|&color| color == Color::Unknown)
    {
        None => vec![instruction.to_vec()], // Base case no unkowns left
        Some(index) => Color::KNOWN
            .into_iter()
            .flat_map(|color| {
                let mut updated_instruction = instruction.to_vec();
                updated_instruction[index] = color;
                get_deterministic_instructions(&updated_instruction)
            })
            .collect(),
    }
}

fn parse_barcodes(input: &str) -> Vec<Barcode> {
    input.lines().map(parse_barcode).collect()
}

fn parse_barcode(line: &str) -> Barcode {
    line.chars().filter_map(parse_color).collect()
}

fn parse_color(c: char) -> Option<Color> {
    match c {
        'r' => Some(Color::Red),
        'o' => Some(Color::Orange),
        'y' => Some(Color::Yellow),
        'g' => Some(Color::Green),
        'b' => Some(Color::Blue),
        'v' => Some(Color::Violet),
        '?' => Some(Color::Unknown),
        '\n' => None,
        _ => panic!("char is not valid color {c:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(4, use_example_data);
        assert_eq!(part1(&example), 16);
    }
}
