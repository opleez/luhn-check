#[path = "../src/lib.rs"]
mod luhn;

use luhn::{append_check_digit, check_digit, validate, LuhnError};

#[test]
fn all_zeroes_are_valid() {
    assert!(validate("0000").unwrap());
}

#[test]
fn long_payload_round_trips() {
    let payload = "49927398716";
    let full = append_check_digit(payload).unwrap();
    assert!(validate(&full).unwrap());
    let last = full.as_bytes()[full.len() - 1] - b'0';
    assert_eq!(check_digit(payload).unwrap(), last);
}

#[test]
fn rejects_spaces() {
    assert_eq!(check_digit("12 3"), Err(LuhnError::NonDigit(' ')));
}

#[test]
fn one_digit_number_can_be_valid() {
    assert!(validate("0").unwrap());
    assert!(!validate("1").unwrap());
}
