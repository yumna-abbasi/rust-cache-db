use crate::command::Command;
use crate::error::ParseError;

pub fn parse_command(input: &str) -> Result<Command, ParseError> {

    let mut parts = input.trim().split_whitespace();
    let command = match parts.next() {
        Some(cmd) => cmd.to_ascii_lowercase(),
        None => return Err(ParseError::UnknownCommand),
    };

    match command.as_str() {
        "quit" => Ok(Command::Quit),
        "keys" => Ok(Command::Keys),
        "set" => {
            let key = match parts.next() {
                Some(key) => key.to_string(),
                None => return Err(ParseError::MissingArguments),
            };
            let value = parts.collect::<Vec<&str>>().join(" ");
            if value.is_empty() {
                return Err(ParseError::MissingArguments);
            }
            Ok(Command::Set { key, value })
        },
        "exists" => match parts.next() {
            Some(key) => Ok(Command::Exists { key: key.to_string() }),
            None => Err(ParseError::MissingArguments),
        },
        "get" => match parts.next() {
            Some(key) => Ok(Command::Get { key: key.to_string() }),
            None => Err(ParseError::MissingArguments),
        },
        "del" => match parts.next() {
            Some(key) => Ok(Command::Delete { key: key.to_string() }),
            None => Err(ParseError::MissingArguments),
        },
        _ => Err(ParseError::UnknownCommand),
    }
}