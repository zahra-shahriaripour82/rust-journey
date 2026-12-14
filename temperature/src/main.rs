#[derive(Debug)]
struct Temperature {
    celsius: f64,
}

impl Temperature {
    fn new(celsius: f64) -> Option<Temperature> {
        if celsius < -273.15 {
            None
        } else {
            Some(Temperature { celsius })
        }
    }

    fn to_fahrenheit(&self) -> f64 {
        self.celsius * 9.0 / 5.0 + 32.0
    }

    fn describe(&self) -> &'static str {
        if self.celsius <= 0.0 {
            "freezing"
        } else if self.celsius < 15.0 {
            "cold"
        } else if self.celsius < 25.0 {
            "nice"
        } else {
            "hot"
        }
    }
}

// so far part one done . but I should checked it again .
fn main() {
    let inputs = ["25", "-300", "abc", "0", "36.6", "-273.15"];
    for i in 0..inputs.len() {
        let text = inputs[i];
        let Ok(celsius) = text.parse::<f64>() else {
            println!("'{}' is not a number", text);
            continue;
        };
        let Some(temp) = Temperature::new(celsius) else {
            println!("{}°C is below absolute zero!", celsius);
            continue;
        };
        println!(
            "{}°C = {:.1}°F ({})",
            temp.celsius,
            temp.to_fahrenheit(),
            temp.describe()
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_absolute_zero_is_none() {
        assert!(Temperature::new(-300.0).is_none());
    }

    #[test]
    fn absolute_zero_is_allowed() {
        assert!(Temperature::new(-273.15).is_some());
    }

    #[test]
    fn converts_to_fahrenheit() {
        let boiling = Temperature::new(100.0).unwrap();
        assert_eq!(boiling.to_fahrenheit(), 212.0);
    }

    #[test]
    fn describes_temperatures() {
        assert_eq!(Temperature::new(-5.0).unwrap().describe(), "freezing");
        assert_eq!(Temperature::new(10.0).unwrap().describe(), "cold");
        assert_eq!(Temperature::new(20.0).unwrap().describe(), "nice");
        assert_eq!(Temperature::new(30.0).unwrap().describe(), "hot");
    }
}
