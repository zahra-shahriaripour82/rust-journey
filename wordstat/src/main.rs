use std::fs;

fn main() {
    let text = fs::read_to_string("sample.txt").expect("Could not read sample.txt");

    println!("--- wordstat ---");
    println!("lines:        {}", count_lines(&text));
    println!("words:        {}", count_words(&text));
    println!("characters:   {}", count_chars(&text));
    println!("bytes:        {}", count_bytes(&text));
    println!("longest word: {}", longest_word(&text));
    println!("average word: {:.2} letters", average_word_length(&text));
}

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
