use std::fs;

pub fn read_input(day: u8, test: bool) -> String {
    let suffix = if test { "_test" } else { "" };
    read_input_file(&format!("{day:02}{suffix}.txt"))
}

/// Reads a file from `inputs/` by name, for days whose parts have different example inputs.
pub fn read_input_file(file_name: &str) -> String {
    let path = format!("{}/inputs/{file_name}", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|err| panic!("could not read {path}: {err}"))
}
