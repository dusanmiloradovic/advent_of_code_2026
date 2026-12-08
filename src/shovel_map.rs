use crate::shovel_map::Command::{At, Between, From};
use crate::utils::read_file;
use regex::Regex;

#[derive(Debug, Clone)]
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

fn is_source(s: &str, c: &Command) -> bool {
    match c {
        Between(x, _, _) => x == s,
        From(x, _, _, _) => x == s,
        At(x, _, _) => x == s,
        Command::Invalid => false,
    }
}

fn find_source(commands: &Vec<Command>, s: &str) -> Option<Command> {
    commands.iter().find(|c| is_source(s, *c)).cloned()
}

fn midway(a: i32, b: i32) -> i32 {
    if a > b {
        a + (a - b) / 2
    } else {
        b + (b - a) / 2
    }
}

fn calc(c: Command, commands: &Vec<Command>) -> (i32, i32) {
    println!("Calculating {:?}", &c);
    match &c {
        At(_, y, x) => {
            println!("{:?}, calculated={:?}", (y, x), c.clone());
            (*y, *x)
        }
        From(_, y, x, source) => {
            let (y1, x1) = calc(find_source(&commands, &source).unwrap(), &commands);
            let ret = (y1 + y, x + x1);
            println!("{:?}, calculated={:?}", ret, c.clone());
            ret
        }
        Between(_, from, to) => {
            let (y1, x1) = calc(find_source(&commands, &from).unwrap(), &commands);
            let (y2, x2) = calc(find_source(&commands, &to).unwrap(), &commands);
            let ret = (((y1 - y2) / 2).abs(), ((x1 - x2) / 2).abs());
            println!("{:?}, calculated={:?}", ret, c.clone());
            ret
        }
        Command::Invalid => (-1, -1),
    }
}

pub fn solve() {
    let lines = read_file("day_7_test.txt");
    let commands: Vec<Command> = lines.iter().map(|s| parse_regex(s)).collect();
    let start = find_source(&commands, "SHOVEL").unwrap();
    println!("{:?}", start);
    let calc = calc(start, &commands);
    println!("calculated={:?}", calc);
}
