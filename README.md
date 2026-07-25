# luhn-check

Small Rust CLI for Luhn check digits. It can generate the digit for a payload, append it, or validate a complete number.

## Behavior

- Accepts ASCII digits only; whitespace and separators are rejected.
- `--check` validates the full number, including the final check digit.
- Without flags, prints the single check digit for the payload.
- `--append` prints the payload plus its computed check digit.
- Exit code `0` means valid or generated, `1` means invalid in check mode.
- Bad input and unknown options exit with code `2`.
- Single-digit payloads are allowed; `0` has check digit `0`.

## Usage

Generate a check digit:

```sh
cargo run --quiet -- 7992739871
# 3
```

Append the digit:

```sh
cargo run --quiet -- 7992739871 --append
# 79927398713
```

Validate a complete number:

```sh
cargo run --quiet -- 79927398713 --check
# valid
```

Invalid numbers print `invalid` and return exit code `1`:

```sh
cargo run --quiet -- 79927398710 --check
# invalid
```

## Caveats

- Input must be a single argument; shell quoting is needed for anything unusual.
- The tool does not strip spaces or hyphens from card-style numbers.
- It validates the checksum only, not whether a number is assigned or real.

## Tests

```sh
cargo test
```
