use crate::shovel_map::Command::{At, Between, From};
use crate::utils::read_file;
use regex::Regex;

#[derive(Debug, Clone, PartialEq)]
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

fn is_dest(s: &str, c: &Command) -> bool {
    match c {
        Between(_, b, c) => s == b || s == c,
        From(_, _, _, x) => x == s,
        At(_, _, _) => false,
        Command::Invalid => false,
    }
}

fn find_dest(commands: &Vec<Command>, s: &str, passed: &mut Vec<Command>) -> Option<Command> {
    let d = commands
        .iter()
        .filter(|c| !passed.contains(*c))
        .find(|c| is_dest(s, *c))
        .cloned();
    if let Some(dd) = d.clone() {
        passed.push(dd);
    }
    d
}

fn midway(a: i32, b: i32) -> i32 {
    a / 2 + b / 2
}

fn calc(c: Command, commands: &Vec<Command>, already_passed: &mut Vec<Command>) -> (i32, i32) {
    println!("Calculating {:?}", &c);
    match &c {
        At(_, y, x) => {
            println!("{:?}, calculated={:?}", (y, x), c.clone());
            (*y, *x)
        }
        From(_, y, x, source) => {
            // let (y1, x1) = calc(find_source(&commands, &source).unwrap(), &commands);
            let (y1, x1) = {
                if let Some(v) = find_source(&commands, &source) {
                    already_passed.push(v.clone());
                    calc(v, &commands, already_passed)
                } else {
                    calc_from_dest(&source, &commands, already_passed)
                }
            };
            let ret = (y1 + y, x + x1);
            println!("{:?}, calculated={:?}", ret, c.clone());
            ret
        }
        Between(_, from, to) => {
            //let (y1, x1) = calc(find_source(&commands, &from).unwrap(), &commands);
            let (y1, x1) = {
                if let Some(v) = find_source(&commands, &from) {
                    already_passed.push(v.clone());
                    calc(v, &commands, already_passed)
                } else {
                    calc_from_dest(&from, &commands, already_passed)
                }
            };
            let (y2, x2) = {
                if let Some(v) = find_source(&commands, &to) {
                    already_passed.push(v.clone());
                    calc(v, &commands, already_passed)
                } else {
                    calc_from_dest(&to, &commands, already_passed)
                }
            };

            //  let (y2, x2) = calc(find_source(&commands, &to).unwrap(), &commands);
            let ret = (midway(y1, y2), midway(x1, x2));
            println!("{:?}, calculated={:?}", ret, c.clone());
            ret
        }
        Command::Invalid => (-1, -1),
    }
}

fn calc_from_dest(
    dest: &str,
    commands: &Vec<Command>,
    already_passed: &mut Vec<Command>,
) -> (i32, i32) {
    let cmd = find_dest(&commands, dest, already_passed).unwrap();
    match &cmd {
        Between(a, b, c) => {
            let source = {
                if b == dest {
                    find_source(&commands, &c)
                } else {
                    find_source(&commands, &b)
                }
            };
            let (y1, x1) = {
                if let Some(s) = source {
                    already_passed.push(s.clone());
                    calc(s, &commands, already_passed)
                } else {
                    calc_from_dest(dest, &commands, already_passed) // retry for the same, we need at least one more, otherwise it fails
                }
            };
            let (y2, x2) = {
                if let Some(s) = find_source(&commands, &a) {
                    already_passed.push(s.clone());
                    calc(s, &commands, already_passed)
                } else {
                    calc_from_dest(dest, &commands, already_passed)
                }
            };

            (2 * y2 - y1, 2 * x2 - x1)
        }
        From(_, y0, x0, a0) => {
            let (dy, dx) = {
                if let Some(s) = find_source(&commands, &a0) {
                    already_passed.push(s.clone());
                    calc(s, &commands, already_passed)
                } else {
                    calc_from_dest(dest, &commands, already_passed)
                }
            };
            (dy - y0, dx - x0)
        }
        At(_, _, _) => (-1, -1), //not supported
        Command::Invalid => (-1, -1),
    }
}

pub fn solve() {
    let lines = read_file("day_7.txt");
    let commands: Vec<Command> = lines.iter().map(|s| parse_regex(s)).collect();
    let start = find_source(&commands, "X").unwrap();
    // println!("{}", midway(456,464));
    // println!("{:?}", start);
    let calc = calc(start, &commands, &mut vec![]);
    println!("calculated={:?}", calc);
}
