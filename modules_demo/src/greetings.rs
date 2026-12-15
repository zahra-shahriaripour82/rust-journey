
pub fn hello(name: &str) -> String {
    format!("Hello, {}!", name)
}

fn secret() -> &'static str {
    "shh"
}

pub fn tell_secret() -> String {
    format!("The secret is: {}", secret()) // inside the box, private is OK
}

pub mod persian {
    pub fn salam(name: &str) -> String {
        format!("سلام {}!", name)
    }
}
