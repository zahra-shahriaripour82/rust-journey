use std::fs;
use std::io;

fn count_lines(path: &str) -> Result<usize, io::Error> {
    let text = fs::read_to_string(path)?; // open, or leave with the error
    Ok(text.lines().count()) // it worked: put the number in Ok
}

fn main() {
    for path in ["notes.txt", "missing.txt"] {
        match count_lines(path) {
            Ok(n) => println!("{}: {} lines", path, n),
            Err(error) => println!("{}: {}", path, error),
        }
    }
}
