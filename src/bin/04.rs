use aoc2026::read_input;

fn main() {
    let use_example_data = false;
    let input = read_input(4, use_example_data);
    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> usize {
    parse_barcodes(input)
        .iter()
        .map(shortest_valid_instruction_length)
        .sum()
}

fn part2(input: &str) -> usize {
    shortest_valid_instruction_length(&parse_barcode(input))
}

type Barcode = Vec<Color>;

#[derive(PartialEq, Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Unknown,
}

fn shortest_valid_instruction_length(barcode: &Barcode) -> usize {
    (1..=barcode.len())
        .find(|&instruction_length| is_valid_instruction_length(barcode, instruction_length))
        .expect("the whole barcode is always a valid instruction")
}

fn is_valid_instruction_length(barcode: &Barcode, instruction_length: usize) -> bool {
    (0..=instruction_length).all(|offset| {
        let column = barcode
            .iter()
            .skip(offset)
            .step_by(instruction_length)
            .copied();
        is_only_one_known_color_in_column(column)
    })
}

fn is_only_one_known_color_in_column(column: impl Iterator<Item = Color>) -> bool {
    let mut known = column.filter(|&color| color != Color::Unknown);
    match known.next() {
        None => true,
        Some(first_color) => known.all(|color| color == first_color),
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
    use aoc2026::read_input_file;

    #[test]
    fn part1_example() {
        let use_example_data = true;
        let example = read_input(4, use_example_data);
        assert_eq!(part1(&example), 16);
    }

    #[test]
    fn part2_example() {
        let example = read_input_file("04_test2.txt");
        assert_eq!(part2(&example), 16);
    }
}
