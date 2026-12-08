#[derive(Debug)]
struct Pet {
    name: String,
    age: u32,
}

impl Pet {
    fn describe(&self) -> String {
        format!("{} is {} years old", self.name, self.age)
    }

    fn birthday(&mut self) {
        self.age += 1
    }

    fn new(name: &str, age: u32) -> Pet {
        Pet {
            name: name.to_string(),
            age,
        }
    }
}

fn main() {
    let mut luna = Pet::new("Luna", 3);
   

    let pana = Pet::new("Pet",4);

years old ", pana.name, pana.age);
   

    println!("{}", luna.describe());
    println!("{}", pana.describe());
}
