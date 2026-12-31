use std::num::ParseIntError;
use thiserror::Error;

#[derive(Debug, PartialEq, Error)]
pub enum DurationError {
    #[error("the text is empty")]
    EmptyInput,

    #[error("the number {0} has no unit")]
    MissingUnit(String),

    #[error("I don't know the unit '{0}'")]
    UnknownUnit(char),

    #[error("a number is wrong: {0}")]
    BadNumber(#[from] ParseIntError),

    #[error("the time is too long ")]
    LongNumber,
}

pub fn parse_duration(text: &str) -> Result<u32, DurationError> {
    if text.is_empty() {
        return Err(DurationError::EmptyInput);
    }
    let mut total = 0;
    let mut number = String::new();
    for c in text.chars() {
        if c.is_ascii_digit() {
            number.push(c);
        } else {
            let value = number.parse::<u32>()?;
            let mintues = match c {
                'h' => value.checked_mul(60).ok_or(DurationError::LongNumber)?,
                'm' => value,
                _ => return Err(DurationError::UnknownUnit(c)),
            };
            total += mintues;

            number.clear();
        }
    }
    if !number.is_empty() {
        return Err(DurationError::MissingUnit(number));
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_text() {
        assert_eq!(parse_duration(""), Err(DurationError::EmptyInput));
    }

    #[test]
    fn a_number_without_a_unit() {
        assert_eq!(
            parse_duration("1h30"),
            Err(DurationError::MissingUnit(String::from("30")))
        );
    }

    #[test]
    fn an_unknown_unit() {
        assert_eq!(parse_duration("5x"), Err(DurationError::UnknownUnit('x')));
    }

    #[test]
    fn a_unit_without_a_number() {
        assert!(parse_duration("h").is_err());
    }

    #[test]
    fn a_very_long_time() {
        assert!(parse_duration("99999999h").is_err());
    }
}
