fn main() {
    println!("Hello, world!");
}

fn fisrt_word(s: &str) -> &str {
    let bytes = s.as_bytes(); // the String as a list of bytes

    for i in 0..bytes.len() {
        if bytes[i] == b '' {    // b' ' = the byte for a space
            return &s[0..i]    // everything before the space
        }
    }
&s[..]

}

fn second_word(s: &str) -> &str {
    let bytes = s.as_bytes();
    let mut start = bytes.len();   // if no space is found, start at the end → ""
    for i in 0..bytes.len() {
        if bytes[i] == b' ' {
            start = i + 1;
            break;
        }
    }
    first_word(&s[start..])        // the first word of the rest!
}

fn last_n(v: &[i32], n: usize) -> &[i32] {
    if n >= v.len() {
        return v;
    }
    &v[v.len() - n..]
}