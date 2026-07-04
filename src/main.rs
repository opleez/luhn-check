#[path = "lib.rs"]
mod luhn;

use std::env;
use std::process::ExitCode;

use luhn::{append_check_digit, check_digit, validate};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Generate,
    Check,
    Append,
}

fn usage(program: &str) -> String {
    format!(
        r#"Usage: {program} <digits> [--check|--append]

Generate the check digit for a payload:
  {program} 7992739871

Validate a full number including its check digit:
  {program} 79927398713 --check

Print the payload with its check digit appended:
  {program} 7992739871 --append"#
    )
}

fn parse_mode(args: &[String]) -> Result<(String, Mode), String> {
    let mut number = None;
    let mut mode = Mode::Generate;
    let mut seen_mode = false;

    for arg in args.iter().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => return Err("help".to_string()),
            "--check" => {
                if seen_mode {
                    return Err("choose only one of --check or --append".to_string());
                }
                seen_mode = true;
                mode = Mode::Check;
            }
            "--append" => {
                if seen_mode {
                    return Err("choose only one of --check or --append".to_string());
                }
                seen_mode = true;
                mode = Mode::Append;
            }
            value if value.starts_with('-') => {
                return Err(format!("unknown option: {value}"));
            }
            value => {
                if number.is_some() {
                    return Err("expected exactly one number".to_string());
                }
                number = Some(value.to_string());
            }
        }
    }

    match number {
        Some(value) => Ok((value, mode)),
        None => Err("missing number".to_string()),
    }
}

fn run(number: &str, mode: Mode) -> Result<bool, String> {
    match mode {
        Mode::Generate => {
            let digit = check_digit(number).map_err(|err| err.to_string())?;
            println!("{digit}");
            Ok(true)
        }
        Mode::Append => {
            let full = append_check_digit(number).map_err(|err| err.to_string())?;
            println!("{full}");
            Ok(true)
        }
        Mode::Check => {
            let valid = validate(number).map_err(|err| err.to_string())?;
            println!("{}", if valid { "valid" } else { "invalid" });
            Ok(valid)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let program = args.first().map(String::as_str).unwrap_or("luhn");

    let (number, mode) = match parse_mode(&args) {
        Ok(parsed) => parsed,
        Err(message) if message == "help" => {
            println!("{}", usage(program));
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("{message}");
            eprintln!();
            eprintln!("{}", usage(program));
            return ExitCode::from(2);
        }
    };

    match run(&number, mode) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::from(1),
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}
