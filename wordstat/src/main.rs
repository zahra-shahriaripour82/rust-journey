use std::env;
use std::fs;
use std::io;
use std::process;

use wordstat::most_common;
use wordstat::word_counts;
use wordstat::{
    average_word_length, count_bytes, count_chars, count_lines, count_words, longest_word,
};

fn main() {
    let args: Vec<String> = env::args().collect();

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

    let counts = word_counts(&text);
    println!("different words: {}", counts.len());
    if let Some((word, count)) = most_common(&counts) {
        println!("most common:  {} ({} times)", word, count);
    }
}
