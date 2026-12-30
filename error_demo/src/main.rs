// use std::fs;
// use std::io;

// fn count_lines(path: &str) -> Result<usize, io::Error> {
//     let text = fs::read_to_string(path)?; // open, or leave with the error
//     Ok(text.lines().count()) // it worked: put the number in Ok
// }

// fn main() {
//     for path in ["notes.txt", "missing.txt"] {
//         match count_lines(path) {
//             Ok(n) => println!("{}: {} lines", path, n),
//             Err(error) => println!("{}: {}", path, error),
//         }
//     }
// }

use std::fmt;
use std::fs;
use std::io;
use std::num::ParseIntError;

#[derive(Debug)]
enum AgeError {
    File(io::Error),
    NotANumber(ParseIntError),
}

// impl fmt::Display for AgeError {
//     fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
//         match self {
//             AgeError::File(error) => write!(f, "can't read the file: {}", error),
//             AgeError::NotANumber(error) => write!(f, "the age is not a number: {}", error),
//         }
//     }
// }

// impl From<io::Error> for AgeError {
//     fn from(error: io::Error) -> AgeError {
//         AgeError::File(error)
//     }
// }

// impl From<ParseIntError> for AgeError {
//     fn from(error: ParseIntError) -> AgeError {
//         AgeError::NotANumber(error)
//     }

//     }


impl From<ParseIntError> for AgeError {
    fn from 
}




impl From<io::Error> for AgeError {
    fn from(error: io::Error) -> AgeError {
        AgeError::File(error)
    }
}

fn read_age(path: &str) -> Result<u32, AgeError> {
    let text = fs::read_to_string(path)?;
    let age = text.trim().parse::<u32>()?;
    Ok(age)
}

fn main() {
    for path in ["age.txt", "wrong.txt", "missing.txt"] {
        match read_age(path) {
            Ok(age) => println!("{}: {} years", path, age),
            Err(error) => println!("{}: {}", path, error),
        }
    }
}
