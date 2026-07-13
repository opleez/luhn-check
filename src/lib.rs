//! Luhn check digit validation and generation.

use std::fmt;

/// Errors returned while reading a numeric string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LuhnError {
    /// The input had no digits.
    Empty,
    /// The input contained a character outside `0..=9`.
    NonDigit(char),
}

impl fmt::Display for LuhnError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "input must contain at least one digit"),
            Self::NonDigit(ch) => write!(f, "invalid character: {ch}"),
        }
    }
}

impl std::error::Error for LuhnError {}

fn parse_digits(input: &str) -> Result<Vec<u8>, LuhnError> {
    if input.is_empty() {
        return Err(LuhnError::Empty);
    }

    let mut digits = Vec::with_capacity(input.len());
    for ch in input.chars() {
        match ch.to_digit(10) {
            Some(digit) => digits.push(digit as u8),
            None => return Err(LuhnError::NonDigit(ch)),
        }
    }

    if digits.is_empty() {
        Err(LuhnError::Empty)
    } else {
        Ok(digits)
    }
}

/// Computes the check digit for a payload that does not include one.
///
/// The returned digit is the value that must be appended to make the full
/// number pass the Luhn checksum.
pub fn check_digit(payload: &str) -> Result<u8, LuhnError> {
    let digits = parse_digits(payload)?;
    let mut sum = 0u32;

    for (index, &digit) in digits.iter().rev().enumerate() {
        let mut value = u32::from(digit);
        if index % 2 == 0 {
            value *= 2;
            if value > 9 {
                value -= 9;
            }
        }
        sum += value;
    }

    Ok(((10 - (sum % 10)) % 10) as u8)
}

/// Returns `true` when the full number, including its final check digit,
/// satisfies the Luhn checksum.
pub fn validate(number: &str) -> Result<bool, LuhnError> {
    let digits = parse_digits(number)?;
    let mut sum = 0u32;

    for (index, &digit) in digits.iter().rev().enumerate() {
        let mut value = u32::from(digit);
        if index % 2 == 1 {
            value *= 2;
            if value > 9 {
                value -= 9;
            }
        }
        sum += value;
    }

    Ok(sum % 10 == 0)
}

/// Appends the computed check digit to the payload.
pub fn append_check_digit(payload: &str) -> Result<String, LuhnError> {
    let check = check_digit(payload)?;
    Ok(format!("{payload}{check}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn known_check_digit() {
        assert_eq!(check_digit("7992739871").unwrap(), 3);
    }

    #[test]
    fn known_valid_number() {
        assert!(validate("79927398713").unwrap());
    }

    #[test]
    fn known_invalid_number() {
        assert!(!validate("79927398710").unwrap());
    }

    #[test]
    fn append_builds_valid_number() {
        let full = append_check_digit("7992739871").unwrap();
        assert_eq!(full, "79927398713");
        assert!(validate(&full).unwrap());
    }

    #[test]
    fn single_zero_has_zero_check_digit() {
        assert_eq!(check_digit("0").unwrap(), 0);
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(check_digit(""), Err(LuhnError::Empty));
    }

    #[test]
    fn rejects_letters() {
        assert_eq!(check_digit("12a"), Err(LuhnError::NonDigit('a')));
    }

    #[test]
    fn short_valid_sequence() {
        assert!(validate("18").unwrap());
        assert!(!validate("17").unwrap());
    }
}
