fn longest_line(text: &str) -> &str {
    // TODO:
    // 1. let mut longest = "";   (an empty &str to start)
    // 2. for each line in text.lines():
    //        if the line has MORE chars than longest → longest = line
    // 3. return longest

    let mut longest = "";
    for line in text.lines() {
        if line.chars().count() > longest.chars().count() {
            longest = line
        }
    }
    longest
}

fn words_longer_than(text: &str, n: usize) -> Vec<&str> {
    // TODO:
    // 1. make an empty Vec called result
    // 2. for each word in text.split_whitespace():
    //        if the word has more than n chars → push it into result
    // 3. return result
    let mut result = Vec::new();

    for word in text.split_whitespace() {
        if word.chars().count() > n {
            result.push(word)
        }
    }
    result
}

fn main() {
    let poem = String::from("Rust is fast\nRust is safe and friendly\nI like it");
    println!("longest: '{}'", longest_line(&poem));
    println!("longest of empty: '{}'", longest_line(""));
    println!("tie: '{}'", longest_line("abc\nxyz"));

    println!("{:?}", words_longer_than("Rust makes memory bugs rare", 4));
    println!("{:?}", words_longer_than("سلام دنیا من", 3));
    println!("{:?}", words_longer_than("a b c", 5));
}
