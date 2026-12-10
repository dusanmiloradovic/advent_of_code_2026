use crate::shovel_map::Command::{At, Between, From};
use crate::utils::{lcm, read_file};
use regex::Regex;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Command {
    Between(String, String, String),
    From(String, i128, i128, String),
    At(String, i128, i128),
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
        let y_coord: i128 = _y_coord.parse().unwrap();
        let x_coord: i128 = _x_coord.parse().unwrap();
        return From(dest.to_string(), y_coord, x_coord, source.to_string());
    }
    if at_regex.is_match(&s) {
        let (_, [at, _y_coord, _x_coord]) = at_regex.captures(&s).unwrap().extract();

        let y_coord: i128 = _y_coord.parse().unwrap();
        let x_coord: i128 = _x_coord.parse().unwrap();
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
    // println!("Finding source for {}", s);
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
    //println!("Finding dest for {}", s);
    commands
        .iter()
        .filter(|c| is_dest(s, *c))
        .cloned()
        .collect()
}

fn midway(a: i128, b: i128) -> i128 {
    a / 2 + b / 2
}

fn middle_value(v0: (i128, i128), v1: (i128, i128)) -> (i128, i128) {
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

fn calc(c: Command, commands: &Vec<Command>, already_passed: &mut Vec<Command>) -> (i128, i128) {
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
) -> (i128, i128) {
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
) -> (i128, i128) {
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
    _cache: &HashMap<String, (i128, i128)>,
    key: &str,
) -> (i128, i128) {
    let mut cache: HashMap<String, (i128, i128)> = _cache.clone();
    let mut new_vec: Vec<Command> = Vec::new();
    println!("iterating over vec of len {}", vec.len());
    if vec.len() == 52 {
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

fn count_variables(commands: &Vec<Command>) -> usize {
    let mut s: HashSet<String> = HashSet::new();
    for c in commands {
        match c {
            Between(a, b, c) => {
                s.insert(a.clone());
                s.insert(b.clone());
                s.insert(c.clone());
            }
            From(a, _, _, b) => {
                s.insert(a.clone());
                s.insert(b.clone());
            }
            At(a, _, _) => {
                s.insert(a.clone());
            }
            Command::Invalid => {}
        }
    }
    s.len()
}

fn get_var(
    var_name: &str,
    lookup: &mut HashMap<String, usize>,
    reverse_lookup: &mut HashMap<usize, String>,
    counter: &mut usize,
) -> usize {
    if let Some(v) = lookup.get(var_name) {
        v.clone()
    } else {
        if *counter == usize::MAX {
            *counter = 0;
        } else {
            *counter = *counter + 1usize;
        }
        lookup.insert(var_name.to_string(), *counter);
        reverse_lookup.insert(*counter, var_name.to_string());
        *counter
    }
}

fn prepare_matrix(commands: &Vec<Command>, size: usize) {
    let mut lookup: HashMap<String, usize> = HashMap::new();
    let mut reverse_lookup: HashMap<usize, String> = HashMap::new();
    let mut var_counter = 0usize;
    let mut matrix = vec![vec![0i128; size]; commands.len()];
    let mut results = vec![(0i128, 0i128); commands.len()];
    let mut counter: usize = usize::MAX;
    let mut command_counter = 0usize;
    let mut solved_vals: HashMap<usize, (i128, i128)> = HashMap::new();
    for c in commands {
        let row = &mut matrix[command_counter];
        match c {
            Between(a, b, c) => {
                let a_coor = get_var(a, &mut lookup, &mut reverse_lookup, &mut counter);
                let b_coor = get_var(b, &mut lookup, &mut reverse_lookup, &mut counter);
                let c_coor = get_var(c, &mut lookup, &mut reverse_lookup, &mut counter);
                row[a_coor] = -2;
                row[b_coor] = 1;
                row[c_coor] = 1;
                // a = b/2 +c/2 => -2a + b + c = (0,0)
            }
            From(a, y, x, b) => {
                let a_coor = get_var(a, &mut lookup, &mut reverse_lookup, &mut counter);
                let b_coor = get_var(b, &mut lookup, &mut reverse_lookup, &mut counter);
                row[a_coor] = -1;
                row[b_coor] = 1;
                results[command_counter] = (*y, *x);
                // a + (y,x) = b => -a + b = (y,x)
            }
            At(a, y, x) => {
                let a_coor = get_var(a, &mut lookup, &mut reverse_lookup, &mut counter);
                row[a_coor] = 1;
                results[command_counter] = (*y, *x);
            }
            Command::Invalid => {}
        }
        command_counter = command_counter + 1;
    }
    // println!("{:?}", matrix);
    // println!("{:?}", results);
    let mut solved = vec![false; commands.len()];
    while solved.iter().any(|&x| !x) {
        for i in 0..commands.len() {
            if solved[i] {
                continue;
            }
            let row = &mut matrix[i];
            if row.iter().filter(|&x| *x != 0).count() == 1 {
                for j in 0..row.len() {
                    if row[j] != 0 {
                        // let j = &row[j];
                        solved[i] = true;
                        let (ry, rx) = results[i].clone();
                        let nr = (ry / row[j], rx / row[j]);
                        solved_vals.insert(j, nr);
                        row[j] = 1; // normalize koef
                        for k in 0..matrix.len() {
                            if solved[k] {
                                continue;
                            }
                            let rrow = &mut matrix[k];
                            if rrow[j] != 0 {
                                let v = rrow[j];
                                let (yval, xval) = results[i];
                                let (exy, exx) = results[k];
                                results[k] = (exy - v * yval, exx - v * xval);
                                rrow[j] = 0; //replacing the value in equasion
                            }
                        }
                        break;
                    }
                }
            }
        }
        // now variable replacement (Gaus alg)
        for i in 0..commands.len() {
            if solved[i] {
                continue;
            }
            let mut row = matrix[i].clone();
            let pos = row.iter().position(|x| *x != 0);
            if pos.is_none() {
                continue;
            }
            let p = pos.unwrap(); // position of the first var
            let valp = row[p];
            for j in i + 1..commands.len() {
                let b_row = &mut matrix[j];
                if b_row[p] == 0 {
                    continue;
                }
                let valb = b_row[p];
                let koef = lcm(valp, valb);
                let koefp = koef / valp;
                let koefb = koef / valb;
                for k in 0..row.len() {
                    row[k] = row[k] * koefp;
                    b_row[k] = b_row[k] * koefb;
                    b_row[k] = b_row[k] - row[k];
                    let (yri, xri) = results[i];
                    results[i] = (yri * koefp, xri * koefp);
                    let (yrj, xrj) = results[j];
                    results[j] = (yrj * koefb, xrj * koefb);
                }
            }
            matrix[i] = row;
        }
    }
}
pub fn solve() {
    let lines = read_file("day_7.txt");
    let _commands: Vec<Command> = lines.iter().map(|s| parse_regex(s)).collect();
    let l = &_commands.len();
    // let commands = filter_dangling(_commands);
    let commands = _commands;
    println!("{}->{}", l, commands.len());
    let start = find_source(&commands, "X").unwrap();
    // println!("{}", midway(456,464));
    // println!("{:?}", start);
    //println!("{:#?}", commands);
    //let calc = calc(start.clone(), &commands, &mut vec![start]);
    //println!("calculated={:?}", calc);
    //println!("{:?}", calc_coor_val("X", &commands, &mut vec![]))

    //  let x = iterate_over_vec(&commands, &HashMap::new(), "X");
    // println!("Got the coordinates {:?}", x);
    let graph = build_graph(&"X", &commands);
    let mut filtered: Vec<Command> = Vec::new();
    for g in graph.values().clone() {
        filtered.extend(g.clone());
    }
    //  let x = iterate_over_vec(&filtered, &HashMap::new(), "X");
    // println!("Got the coordinates {:?}", x);
    println!("{:?}", count_variables(&filtered));
    prepare_matrix(&filtered, count_variables(&filtered));
    println!("{}", lcm(2, 5));
}
