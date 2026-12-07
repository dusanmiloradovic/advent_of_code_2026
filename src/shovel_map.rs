use crate::shovel_map::Command::{At, Between, From};
use crate::utils::read_file;
use regex::Regex;

#[derive(Debug)]
enum Command {
    Between(String, String, String),
    From(String, i32, i32, String),
    At(String, i32, i32),
    Invalid,
}
fn parse_regex(s: &str) -> Command {
    let between_regex = Regex::new(r"(.*) is between (.*) and (.*)").unwrap();
    let at_regex = Regex::new(r"(.*) is at (.*),(.*)").unwrap();
    let from_regex = Regex::new(r"(.*) is (.*),(.*) from (.*)").unwrap();
    if between_regex.is_match(&s) {
        let (_, [from, between_a, between_b]) = between_regex.captures(&s).unwrap().extract();

        return Between(
            from.to_string(),
            between_a.to_string(),
            between_b.to_string(),
        );
    }
    if from_regex.is_match(&s) {
        let (_, [dest, _y_coord, _x_coord, source]) = from_regex.captures(&s).unwrap().extract();
        let y_coord: i32 = _y_coord.parse().unwrap();
        let x_coord: i32 = _x_coord.parse().unwrap();
        return From(dest.to_string(), y_coord, x_coord, source.to_string());
    }
    if at_regex.is_match(&s) {
        let (_, [at, _y_coord, _x_coord]) = at_regex.captures(&s).unwrap().extract();

        let y_coord: i32 = _y_coord.parse().unwrap();
        let x_coord: i32 = _x_coord.parse().unwrap();
        return At(at.to_string(), y_coord, x_coord);
    }
    Command::Invalid
}
pub fn solve() {
    let lines = read_file("day_7.txt");
    let commands: Vec<Command> = lines.iter().map(|s| parse_regex(s)).collect();
    for c in commands {
        println!("{:?}", c);
    }
}
