mod command;
mod error;
mod parser;

fn main() {

    let input = "Exists time";
    let result = parser::parse_command(input);
    println!("{:?}", result);
}
