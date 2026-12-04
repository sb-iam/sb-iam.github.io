use std::{collections::HashSet, env, ffi::OsString, fs, process::ExitCode, str};

fn input_path() -> Option<(OsString, bool)> {
    let mut args = env::args_os().skip(1);
    let mut first = args.next()?;
    let quiet = first == "--quiet";
    if quiet {
        first = args.next()?;
    }
    let path = if first == "--" {
        args.next()?
    } else if first.as_encoded_bytes().starts_with(b"-") {
        return None;
    } else {
        first
    };

    args.next().is_none().then_some((path, quiet))
}

fn skip_digits(bytes: &[u8]) -> &[u8] {
    let count = bytes.iter().take_while(|byte| byte.is_ascii_digit()).count();
    &bytes[count..]
}

// Parser errors carry the number of bytes remaining at the failure position.
type ParseResult<T = ()> = Result<T, usize>;

fn parse_number(input: &mut &str) -> ParseResult {
    let bytes = input.as_bytes();
    let unsigned = bytes.strip_prefix(b"-").unwrap_or(bytes);
    let mut rest = match unsigned {
        [b'0', rest @ ..] => rest,
        [b'1'..=b'9', rest @ ..] => skip_digits(rest),
        _ => return Err(unsigned.len()),
    };

    if let Some(fraction) = rest.strip_prefix(b".") {
        rest = skip_digits(fraction);
        if rest.len() == fraction.len() {
            return Err(rest.len());
        }
    }
    if let [b'e' | b'E', exponent @ ..] = rest {
        let digits = match exponent {
            [b'+' | b'-', digits @ ..] => digits,
            _ => exponent,
        };
        rest = skip_digits(digits);
        if rest.len() == digits.len() {
            return Err(rest.len());
        }
    }

    // The number grammar consumes only ASCII bytes, so this is a UTF-8 boundary.
    *input = &input[bytes.len() - rest.len()..];
    Ok(())
}

fn hex_quad(chars: &mut str::Chars<'_>) -> ParseResult<u32> {
    let mut unit = 0;
    for _ in 0..4 {
        let remaining = chars.as_str().len();
        let digit = chars.next().and_then(|ch| ch.to_digit(16)).ok_or(remaining)?;
        unit = unit * 16 + digit;
    }
    Ok(unit)
}

fn unicode_escape(chars: &mut str::Chars<'_>, escape: usize) -> ParseResult<char> {
    let high = hex_quad(chars)?;
    let scalar = if (0xd800..=0xdbff).contains(&high) {
        if chars.next() != Some('\\') || chars.next() != Some('u') {
            return Err(escape);
        }
        let low = hex_quad(chars).map_err(|_| escape)?;
        if !(0xdc00..=0xdfff).contains(&low) {
            return Err(escape);
        }
        0x10000 + ((high - 0xd800) << 10) + (low - 0xdc00)
    } else {
        high
    };
    char::from_u32(scalar).ok_or(escape)
}

fn parse_string(input: &mut &str, mut emit: impl FnMut(char)) -> ParseResult {
    let body = input.strip_prefix('"').ok_or(input.len())?;
    let mut chars = body.chars();
    loop {
        let remaining = chars.as_str().len();
        let ch = chars.next().ok_or(remaining)?;
        let decoded = match ch {
            '"' => {
                *input = chars.as_str();
                return Ok(());
            }
            '\u{0000}'..='\u{001f}' => return Err(remaining),
            '\\' => {
                let letter = chars.as_str().len();
                match chars.next() {
                    Some(escaped @ ('"' | '\\' | '/')) => escaped,
                    Some('b') => '\u{0008}',
                    Some('f') => '\u{000c}',
                    Some('n') => '\n',
                    Some('r') => '\r',
                    Some('t') => '\t',
                    Some('u') => unicode_escape(&mut chars, remaining)?,
                    _ => return Err(letter),
                }
            }
            _ => ch,
        };
        emit(decoded);
    }
}

const MAX_DEPTH: usize = 128;

fn skip_whitespace(input: &mut &str) {
    *input = input.trim_start_matches([' ', '\t', '\n', '\r']);
}

fn consume(input: &mut &str, token: &str) -> bool {
    let Some(rest) = input.strip_prefix(token) else {
        return false;
    };
    *input = rest;
    true
}

fn parse_literal(input: &mut &str, literal: &str) -> ParseResult {
    if consume(input, literal) {
        return Ok(());
    }
    let matched = input.bytes().zip(literal.bytes()).take_while(|(a, b)| a == b).count();
    Err(input.len() - matched)
}

fn parse_value(input: &mut &str, depth: usize) -> ParseResult {
    skip_whitespace(input);
    match input.as_bytes().first().copied() {
        Some(b'[' | b'{') if depth == MAX_DEPTH => Err(input.len()),
        Some(b'[') => parse_container(input, depth + 1, "]", false),
        Some(b'{') => parse_container(input, depth + 1, "}", true),
        Some(b'"') => parse_string(input, |_| {}),
        Some(b'n') => parse_literal(input, "null"),
        Some(b't') => parse_literal(input, "true"),
        Some(b'f') => parse_literal(input, "false"),
        Some(b'-' | b'0'..=b'9') => parse_number(input),
        _ => Err(input.len()),
    }
}

fn parse_container(input: &mut &str, depth: usize, close: &str, object: bool) -> ParseResult {
    *input = &input[1..];
    skip_whitespace(input);
    if consume(input, close) {
        return Ok(());
    }

    let mut names = object.then(HashSet::new);
    loop {
        if let Some(names) = &mut names {
            let name_start = input.len();
            let mut name = String::new();
            parse_string(input, |scalar| name.push(scalar))?;
            if !names.insert(name) {
                return Err(name_start);
            }
            skip_whitespace(input);
            if !consume(input, ":") {
                return Err(input.len());
            }
        }
        parse_value(input, depth)?;

        skip_whitespace(input);
        if consume(input, close) {
            return Ok(());
        }
        if !consume(input, ",") {
            return Err(input.len());
        }
        skip_whitespace(input);
    }
}

fn valid_json(mut input: &str) -> ParseResult {
    parse_value(&mut input, 0)?;
    skip_whitespace(&mut input);
    input.is_empty().then_some(()).ok_or(input.len())
}

fn validate(bytes: &[u8]) -> Result<(), usize> {
    let input = str::from_utf8(bytes).map_err(|error| error.valid_up_to())?;
    valid_json(input).map_err(|remaining| bytes.len() - remaining)
}

fn line_column(prefix: &[u8]) -> (usize, usize) {
    let mut line = 1;
    let mut line_start = 0;
    for (index, &byte) in prefix.iter().enumerate() {
        if byte == b'\n' {
            line += 1;
            line_start = index + 1;
        }
    }
    (line, prefix.len() - line_start + 1)
}

fn main() -> ExitCode {
    let Some((path, quiet)) = input_path() else {
        eprintln!("usage: jcheck [--quiet] FILE");
        return ExitCode::from(2);
    };
    let Ok(bytes) = fs::read(path) else {
        eprintln!("error: cannot read input");
        return ExitCode::from(2);
    };

    match validate(&bytes) {
        Ok(()) => {
            if !quiet {
                println!("valid");
            }
            ExitCode::SUCCESS
        }
        Err(offset) => {
            if !quiet {
                let (line, column) = line_column(&bytes[..offset]);
                eprintln!("invalid JSON at line {line} column {column}");
            }
            ExitCode::from(1)
        }
    }
}
