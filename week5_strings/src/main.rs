fn main() {
    let s = "héllo 🦀";
    println!("bytes: {}", s.len());
    println!("chars: {}", s.chars().count());
    for c in s.chars() {
        print!("[{}:{}] ", c, c.len_utf8()); // each char and its size in bytes
    }
    println!();

    let fa = "سلام";
    println!("{} bytes, {} chars", fa.len(), fa.chars().count());
}

fn first_char(s: &str) -> &str {
    &s[0..1]
}

// compiled

fn fixed() -> &'static str {
    "always here"
}

// compiled

fn make_greeting() -> &str {
    let s = String::from("hello");
    &s
}

//compiled

fn add_greeting(name: &str) -> &str {
    let s = format!("hello {}", name);
    &s
}

// not compiled
