use std::io;

/// Reads one line from the keyboard, without spaces or the Enter key at the ends.
const MILES_PER_KM: f64 = 0.621371;
const POUNDS_PER_KG: f64 = 2.20462;

fn ask(prompt: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input.trim().to_string()
}

fn ask_number(prompt: &str) -> f64 {
    loop {
        let input = ask(prompt);
        match input.parse::<f64>() {
            Ok(num) => return num,
            Err(_) => println!("'{input}' is not a number, try again."),
        }
    }
}

fn show(value: f64, from_unit: &str, result: f64, to_unit: &str) {
    println!("{value} {from_unit} = {result:.1} {to_unit}");
}

// fn read_line() -> String {
//     let mut input = String::new();
//     io::stdin()
//         .read_line(&mut input)
//         .expect("Failed to read line");
//     input.trim().to_string()
// }

/// Keeps asking until the user types a valid number.
// fn read_number() -> f64 {
//     loop {
//         let input = read_line();
//         match input.parse::<f64>() {
//             Ok(num) => return num,
//             Err(_) => println!("'{input}' is not a number, try again:"),
//         }
//     }
// }

fn celsius_to_fahrenheit(c: f64) -> f64 {
    c * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}

fn km_to_miles(km: f64) -> f64 {
    km * MILES_PER_KM
}

fn miles_to_km(miles: f64) -> f64 {
    miles / MILES_PER_KM
}

fn kg_to_pounds(kg: f64) -> f64 {
    kg * POUNDS_PER_KG
}

fn pounds_to_kg(lb: f64) -> f64 {
    lb / POUNDS_PER_KG
}

fn main() {
    loop {
        let choice =
            ask("\n1) °C→°F  2) °F→°C  3) km→miles  4) miles→km  5) kg→lb  6) lb→kg  q) quit");
        match choice.as_str() {
            "1" => {
                let c = ask_number("Temperature in °C:");
                show(c, "°C", celsius_to_fahrenheit(c), "°F");
            }
            "2" => {
                let f = ask_number("Temperature in °F:");
                show(f, "°F", fahrenheit_to_celsius(f), "°C");
            }
            "3" => {
                let km = ask_number("Distance in km:");
                show(km, "km", km_to_miles(km), "miles");
            }
            "4" => {
                let miles = ask_number("Distance in miles:");
                show(miles, "miles", miles_to_km(miles), "km");
            }
            "5" => {
                let kg = ask_number("Weight in kg:");
                show(kg, "kg", kg_to_lb(kg), "lb");
            }
            "6" => {
                let lb = ask_number("Weight in lb:");
                show(lb, "lb", lb_to_kg(lb), "kg");
            }
            "q" => {
                println!("Bye!");
                break;
            }
            _ => println!("Please choose 1-6 or q."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn approx_eq(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn boiling_point() {
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
    }

    #[test]
    fn freezing_point() {
        assert_eq!(celsius_to_fahrenheit(0.0), 32.0);
    }

    #[test]
    fn minus_forty_is_the_same() {
        assert_eq!(celsius_to_fahrenheit(-40.0), -40.0);
    }

    #[test]
    fn boiling_point_revese() {
        assert_eq!(fahrenheit_to_celsius(212.0), 100.0);
    }

    #[test]
    fn float_fixed() {
        assert!(approx_eq(0.1 + 0.2, 0.3));
    }

    #[test]
    fn ten_km_from_miles() {
        assert_eq!(miles_to_km(6.21371), 10.0);
    }

    #[test]
    fn one_kg_in_pounds() {
        assert_eq!(kg_to_pounds(1.0), 2.20462);
    }

    #[test]
    fn pounds_back_to_one_kg() {
        assert_eq!(pounds_to_kg(2.20462), 1.0);
    }

    #[test]
    fn km_round_trip() {
        let back = miles_to_km(km_to_miles(7.3));
        assert!(approx_eq(back, 7.3));
    }
}
