use crate::shovel_map::Command::{At, Between, From};
use crate::utils::read_file;
use regex::Regex;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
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

fn find_all_dest(commands: &Vec<Command>, s: &str) -> Vec<Command> {
    commands
        .iter()
        .filter(|c| is_dest(s, *c))
        .cloned()
        .collect()
}

fn midway(a: i32, b: i32) -> i32 {
    a / 2 + b / 2
}

fn middle_value(v0: (i32, i32), v1: (i32, i32)) -> (i32, i32) {
    (midway(v0.0, v1.0), midway(v0.1, v1.1))
}

fn get_sources(c: &Command) -> Vec<String> {
    match c {
        Between(a, b, c) => vec![a.clone(), b.clone(), c.clone()],
        From(a, _, _, b) => vec![a.clone(), b.clone()],
        At(a, _, _) => vec![a.clone()],
        Command::Invalid => vec![],
    }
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

fn filter_dangling(commands: Vec<Command>) -> Vec<Command> {
    let mut ret = Vec::new();
    let mut sources: Vec<String> = Vec::new();
    let mut destinations: Vec<String> = Vec::new();
    for c in &commands {
        match c {
            Between(s, d1, d2) => {
                sources.push(s.clone());
                destinations.push(d1.clone());
                destinations.push(d2.clone());
            }
            From(s, _, _, d) => {
                sources.push(s.clone());
                destinations.push(d.clone());
            }
            At(s, _, _) => {
                sources.push(s.clone());
            }
            Command::Invalid => {}
        }
    }
    for c in &commands {
        match c {
            Between(s, d1, d2) => {
                if (sources.contains(&d1)
                    || destinations.iter().filter(|d| *d == d1).take(2).count() > 1)
                    && (sources.contains(&d2)
                        || destinations.iter().filter(|d| *d == d2).take(2).count() > 1)
                {
                    ret.push(c.clone());
                }
            }
            From(s, _, _, _d) => {
                if sources.contains(&_d)
                    || destinations.iter().filter(|d| *d == _d).take(2).count() > 1
                {
                    ret.push(c.clone())
                }
            }
            _ => {
                ret.push(c.clone());
            }
        }
    }
    ret
}

fn calc_coor_val(
    v: &str,
    commands: &Vec<Command>,
    already_passed: &mut Vec<Command>,
) -> (i32, i32) {
    if let Some(c) = find_source(commands, v) {
        already_passed.push(c.clone());
        match c {
            Between(_, b, c) => middle_value(
                calc_coor_val(&b, commands, already_passed),
                calc_coor_val(&c, commands, already_passed),
            ),
            From(_, y, x, a) => {
                let (y1, x1) = calc_coor_val(&a, commands, already_passed);
                (y1 + y, x1 + x)
            }
            At(_, y, x) => (y, x),
            Command::Invalid => (-1, -1),
        }
    } else {
        let cc = find_dest(commands, v, already_passed);
        if let Some(_c) = cc {
            match _c {
                Between(a, b, c) => {
                    let (y0, x0) = calc_coor_val(&a, commands, already_passed);
                    if (v == b) {
                        // c = a/2 + b/2
                        // b = 2 c-a
                        let (y1, x1) = calc_coor_val(&c, commands, already_passed); //c
                        (2 * y1 - y0, 2 * x1 - x0)
                    } else {
                        let (y1, x1) = calc_coor_val(&b, commands, already_passed); //b
                        (2 * y1 - y0, 2 * x1 - x0)
                    }
                }
                From(a, y, x, b) => {
                    let (y0, x0) = calc_coor_val(&a, commands, already_passed);
                    (y - y0, x - x0)
                }
                _ => {
                    println!("shouldn't be here {:?} ", _c);
                    panic!("shouldn't happen");
                }
            }
        } else {
            println!("Couldn't find anything for {}", v);
            panic!("shouldn't happen");
        }
    }
}

pub fn iterate_over_vec(
    vec: &Vec<Command>,
    _cache: &HashMap<String, (i32, i32)>,
    key: &str,
) -> (i32, i32) {
    let mut cache: HashMap<String, (i32, i32)> = _cache.clone();
    let mut new_vec: Vec<Command> = Vec::new();
    println!("iterating over vec of len {}", vec.len());
    if vec.len() == 482 {
        println!("{:?}", vec);
        panic!("Not working")
    }
    for v in vec {
        match v {
            Between(a, b, c) => {
                let cache_a = cache.get(a);
                let cache_b = cache.get(b);
                let cache_c = cache.get(c);
                if let Some((y_c_val, x_c_val)) = cache_c
                    && let Some((y_b_val, x_b_val)) = cache_b
                {
                    let v = (y_c_val / 2 + y_b_val / 2, x_c_val / 2 + x_b_val / 2);
                    cache.insert(a.clone(), v);
                } else if let Some((y_a_val, x_a_val)) = cache_a
                    && let Some((y_b_val, x_b_val)) = cache_b
                {
                    let v = (2 * y_a_val - y_b_val, 2 * x_a_val - x_b_val);
                    cache.insert(c.clone(), v);
                } else if let Some((y_a_val, x_a_val)) = cache_a
                    && let Some((y_c_val, x_c_val)) = cache_c
                {
                    let v = (2 * y_a_val - y_c_val, 2 * x_a_val - x_c_val);
                    cache.insert(c.clone(), v);
                } else {
                    if let Some(_a) = cache_a {
                        println!("Only a is found {:?}", a);
                    }
                    if let Some(_b) = cache_b {
                        println!("Only b is found {:?}", b);
                    }
                    if let Some(_c) = cache_c {
                        println!("Only a is found {:?}", c);
                    }
                    new_vec.push(v.clone());
                }
            }
            From(a, y, x, b) => {
                if let Some((ay, ax)) = cache.get(a) {
                    let v = (*ay + *y, *ax + *x);
                    cache.insert(b.clone(), v);
                } else if let Some((by, bx)) = cache.get(b) {
                    let v = (*by - *y, *bx - *x);
                    cache.insert(a.clone(), v);
                } else {
                    new_vec.push(v.clone());
                }
            }
            At(a, y, x) => {
                cache.insert(a.clone(), (*y, *x));
            }
            Command::Invalid => {}
        }
    }

    if let Some(k) = cache.get(key) {
        return k.clone();
    } else if new_vec.is_empty() {
        println!("Didn't find it ");
        panic!("boom");
    } else {
        return iterate_over_vec(&mut new_vec, &cache, key);
    }
}

fn build_graph(start: &str, commands: &Vec<Command>) -> HashMap<String, HashSet<Command>> {
    let mut ret = HashMap::new();
    let mut passed: Vec<String> = Vec::new();
    let mut bfs: VecDeque<String> = VecDeque::new();
    let start = find_source(&commands, "X").unwrap();
    bfs.push_back("X".to_string());
    while !bfs.is_empty() {
        let curr = bfs.pop_front().unwrap();
        if passed.contains(&curr) {
            continue;
        }
        passed.push(curr.clone());
        let mut s: HashSet<Command> = HashSet::new();
        if let Some(v) = find_source(commands, &curr) {
            s.insert(v);
        }
        let vv = find_all_dest(commands, &curr);
        s.extend(vv);
        ret.insert(curr, s.clone());
        for _s in s {
            let sources = get_sources(&_s);
            bfs.extend(sources);
        }
    }
    ret
}
pub fn solve() {
    let lines = read_file("day_7.txt");
    let _commands: Vec<Command> = lines.iter().map(|s| parse_regex(s)).collect();
    let l = &_commands.len();
    let commands = filter_dangling(_commands);
    println!("{}->{}", l, commands.len());
    let start = find_source(&commands, "X").unwrap();
    // println!("{}", midway(456,464));
    // println!("{:?}", start);
    //println!("{:#?}", commands);
    //let calc = calc(start.clone(), &commands, &mut vec![start]);
    //println!("calculated={:?}", calc);
    //println!("{:?}", calc_coor_val("X", &commands, &mut vec![]))

    //let x = iterate_over_vec(&commands, &HashMap::new(), "X");
   // println!("Got the coordinates {:?}", x);
    let graph = build_graph(&"X",&commands);
    println!("{:?}", graph);
}
