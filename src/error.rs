#[derive(Debug)]
pub enum ParseError {
    UnknownCommand,
    MissingArguments,
}