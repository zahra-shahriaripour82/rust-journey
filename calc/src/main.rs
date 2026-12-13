use std::io;

#[derive(Debug, PartialEq)]
enum Command {
    Add(i32),
    Sub(i32),
    Mul(i32),
    Show,
    Quit,
    Reset,
}

fn ask(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

fn parse_number(word: Option<&str>) -> Option<i32> {
    let Some(text) = word else {
        return None;
    };
    match text.parse::<i32>() {
        Ok(n) => Some(n),
        Err(_) => None,
    }
}

fn parse_command(line: &str) -> Option<Command> {
    let mut words = line.split_whitespace();
    let Some(name) = words.next() else {
        return None;
    };
    match name {
        "add" => {
            if let Some(n) = parse_number(words.next()) {
                Some(Command::Add(n))
            } else {
                None
            }
        }
        "sub" => {
            if let Some(n) = parse_number(words.next()) {
                Some(Command::Sub(n))
            } else {
                None
            }
        }

        "mul" => {
            if let Some(n) = parse_number(words.next()) {
                Some(Command::Mul(n))
            } else {
                None
            }
        }
        "reset" => Some(Command::Reset),
        "show" => Some(Command::Show),
        "quit" => Some(Command::Quit),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_add_with_a_number() {
        assert_eq!(parse_command("add 5"), Some(Command::Add(5)));
    }

    #[test]
    fn parses_sub_with_a_negative_number() {
        assert_eq!(parse_command("sub -2"), Some(Command::Sub(-2)));
    }

    #[test]
    fn unknown_word_is_none() {
        assert_eq!(parse_command("fly"), None);
    }

    #[test]
    fn parses_show_and_quit() {
        assert_eq!(parse_command("show"), Some(Command::Show));
        assert_eq!(parse_command("quit"), Some(Command::Quit));
    }

    #[test]
    fn add_without_a_number_is_none() {
        assert_eq!(parse_command("add"), None);
        assert_eq!(parse_command("add abc"), None);
    }

    #[test]
    fn empty_line_is_none() {
        assert_eq!(parse_command(""), None);
    }
}

fn main() {
    let mut total = 0;
    println!("Mini calculator. Commands: add 5, sub 3, show, quit");
    loop {
        let line = ask(">");
        let Some(command) = parse_command(&line) else {
            println!("Unknown command. Try: add 5, sub 3, show, quit");
            continue;
        };
        match command {
            Command::Add(n) => total += n,
            Command::Sub(n) => total -= n,
            Command::Show => println!("total = {}", total),
            Command::Mul(n) => total *= n,
            Command::Reset => total = 0,
            Command::Quit => break,
        }
    }
    println!("Bye! Final total: {}", total);
}
