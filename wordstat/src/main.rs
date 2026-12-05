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

    #[test]
    fn trailing_newline_is_not_an_extra_line() {
        assert_eq!(count_lines("one\ntwo\n"), 2);
    }

    #[test]
    fn empty_line_in_the_middle_counts() {
        assert_eq!(count_lines("a\n\nb"), 3);
    }

    #[test]
    fn empty_text_has_zero_lines() {
        assert_eq!(count_lines(""), 0);
    }

    #[test]
    fn extra_spaces_do_not_make_extra_words() {
        assert_eq!(count_words("  many   spaces  here "), 3);
    }

    #[test]
    fn newline_separates_words() {
        assert_eq!(count_words("hello\nworld"), 2);
    }

    #[test]
    fn empty_text_has_zero_words() {
        assert_eq!(count_words(""), 0);
    }

    #[test]
    fn persian_chars_and_bytes_differ() {
        assert_eq!(count_chars("سلام"), 4);
        assert_eq!(count_bytes("سلام"), 8);
    }

    #[test]
    fn emoji_is_one_char_but_four_bytes() {
        assert_eq!(count_chars("🦀"), 1);
        assert_eq!(count_bytes("🦀"), 4);
    }

    #[test]
    fn finds_longest_word() {
        assert_eq!(longest_word("Rust is really fun"), "really");
    }

    #[test]
    fn first_word_wins_a_tie() {
        assert_eq!(longest_word("abc xyz"), "abc");
    }

    #[test]
    fn longest_word_counts_chars_not_bytes() {
        assert_eq!(longest_word("🦀🦀🦀 hello"), "hello");
    }

    #[test]
    fn longest_word_of_empty_text_is_empty() {
        assert_eq!(longest_word(""), "");
    }

    #[test]
    fn average_of_simple_words() {
        assert_eq!(average_word_length("ab cdef"), 3.0);
    }

    #[test]
    fn average_of_persian_words() {
        assert_eq!(average_word_length("سلام دنیا"), 4.0);
    }

    #[test]
    fn average_of_empty_text_is_zero() {
        assert_eq!(average_word_length(""), 0.0);
    }
}
