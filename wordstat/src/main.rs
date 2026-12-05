use std::env;
use std::fs;
use std::io;
use std::process;

fn count_lines(text: &str) -> usize {
    let mut count = 0;
    for _line in text.lines() {
        count += 1;
    }
    count
}

fn count_words(text: &str) -> usize {
    let mut count = 0;
    for _word in text.split_whitespace() {
        count += 1;
    }
    count
}

fn count_chars(text: &str) -> usize {
    text.chars().count()
}

fn count_bytes(text: &str) -> usize {
    text.len()
}

fn longest_word(text: &str) -> &str {
    let mut longest = "";
    for word in text.split_whitespace() {
        if word.chars().count() > longest.chars().count() {
            longest = word;
        }
    }
    longest
}

fn average_word_length(text: &str) -> f64 {
    let words = count_words(text);
    if words == 0 {
        return 0.0;
    }
    let mut total = 0;
    for word in text.split_whitespace() {
        total += word.chars().count();
    }
    total as f64 / words as f64
}

// No .clone() in this project: main owns the text,
// and every function only borrows it as &str.
fn main() {
    let args: Vec<String> = env::args().collect();
    // println!("{:?}", args);

    let text = if args.len() > 1 {
        let path = &args[1];
        match fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("Error: could not read '{}': {}", path, e);
                process::exit(1);
            }
        }
    } else {
        match io::read_to_string(io::stdin()) {
            Ok(content) => content,
            Err(e) => {
                eprintln!("Error: could not read stdin: {}", e);
                process::exit(1);
            }
        }
    };
    println!("--- wordstat ---");
    println!("lines:        {}", count_lines(&text));
    println!("words:        {}", count_words(&text));
    println!("characters:   {}", count_chars(&text));
    println!("bytes:        {}", count_bytes(&text));
    println!("longest word: {}", longest_word(&text));
    println!("average word: {:.2} letters", average_word_length(&text));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_lines() {
        assert_eq!(count_lines("one\ntwo\nthree"), 3);
    }
}
