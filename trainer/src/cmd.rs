use std::io::{self, BufRead};

fn parse_cmd_arg(line: &str) -> Option<(&str, &str)> {
    let line = line.strip_suffix('\n').unwrap_or(line);
    let line = line.strip_suffix('\r').unwrap_or(line);

    let (cmd, arg) = line.split_once(' ')?;
    let valid_token = |s: &str| !s.is_empty() && !s.chars().any(char::is_whitespace);

    if valid_token(cmd) && valid_token(arg) {
        Some((cmd, arg))
    } else {
        None
    }
}

pub fn command_line_input() -> Option<(String, String)> {
    let stdin = io::stdin();
    let mut line = String::new();

    if stdin.lock().read_line(&mut line).ok()? == 0 {
        return None; // EOF
    }

    let (cmd, arg) = parse_cmd_arg(&line)?;
    Some((cmd.to_string(), arg.to_string()))
}