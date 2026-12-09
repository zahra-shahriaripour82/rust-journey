#[derive(Debug)]
enum Light {
    Red,
    Yellow,
    Green,
}

impl Light {
    fn action(&self) -> &'static str {
        match self {
            Light::Red => "Stop!",
            Light::Yellow => "Get ready",
            Light::Green => "Go!",
        }
    }

    fn next(&self) -> Light {
        match self {
            Light::Red => Light::Green,
            Light::Green => Light::Yellow,
            Light::Yellow => Light::Red,
        }
    }
}

fn parse_light(text: &str) -> Option<Light> {
    match text {
        "red" => Some(Light::Red),
        "yellow" => Some(Light::Yellow),
        "green" => Some(Light::Green),
        _other => None,
    }
}

fn main() {
    let mut light = Light::Red;
    for _ in 0..4 {
        println!("{:?}: {}", light, light.action());
        light = light.next();
    }

    let inputs = ["green", "blue", "red"];
    for i in 0..inputs.len() {
        match parse_light(inputs[i]) {
            Some(light) => println!("'{}' → {:?}: {}", inputs[i], light, light.action()),
            None => println!("'{}' → not a light!", inputs[i]),
        }
    }
}
