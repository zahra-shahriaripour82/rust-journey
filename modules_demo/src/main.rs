mod greetings;
use greetings::persian;

fn main() {
    println!("{}", greetings::hello("Zahra"));
    println!("{}", greetings::tell_secret());
    println!("{}", persian::salam("Zahra"));
}
