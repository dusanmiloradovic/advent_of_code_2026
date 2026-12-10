use crate::shovel_map::Command::{At, Between, From};
use crate::utils::read_file;
use regex::Regex;
use std::cmp::PartialEq;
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

fn find_source(commands: &HashSet<Command>, s: &str) -> Option<Command> {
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

fn find_all_dest(commands: &HashSet<Command>, s: &str) -> Vec<Command> {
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

fn build_graph(start: &str, commands: &HashSet<Command>) -> HashMap<String, HashSet<Command>> {
    let mut ret = HashMap::new();
    let mut passed: Vec<String> = Vec::new();
    let mut bfs: VecDeque<String> = VecDeque::new();
    bfs.push_back(start.to_string());
    while !bfs.is_empty() {
        let curr = bfs.pop_front().unwrap();
        if passed.contains(&curr) {
            continue;
        }
        passed.push(curr.clone());
        let mut s: HashSet<Command> = HashSet::new();
        // a variable can be the subject of several commands: take all of them
        s.extend(commands.iter().filter(|c| is_source(&curr, c)).cloned());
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

#[derive(Clone, Debug)]
enum MatrixElement {
    Koef(f64),
    Coordinate((f64, f64)),
}
const EPSILON: f64 = f64::EPSILON * 10000f64; //still miniscule

impl MatrixElement {
    fn is_zero(&self) -> bool {
        match &self {
            MatrixElement::Koef(x) => x.abs() < EPSILON,
            MatrixElement::Coordinate((x, y)) => x.abs() < EPSILON && y.abs() < EPSILON,
        }
    }
    fn to_str(&self) -> String {
        match &self {
            MatrixElement::Koef(x) => x.to_string(),
            MatrixElement::Coordinate((y, x)) => format!("({},{})", y.to_string(), x.to_string()),
        }
    }
    fn mul(&self, koef: f64) -> Self {
        match &self {
            MatrixElement::Koef(k) => {
                if self.is_zero() {
                    MatrixElement::Koef(0f64) //rounding error propagates
                } else {
                    MatrixElement::Koef(k * koef)
                }
            }
            MatrixElement::Coordinate((y, x)) => {
                if self.is_zero() {
                    MatrixElement::Coordinate((0f64, 0f64))
                } else {
                    MatrixElement::Coordinate((y * koef, x * koef))
                }
            }
        }
    }

    fn koef_value(&self) -> f64 {
        match &self {
            MatrixElement::Koef(x) => *x,
            MatrixElement::Coordinate(_) => panic!("Invalid case"),
        }
    }

    fn koef(&self, another: &MatrixElement) -> f64 {
        match &self {
            MatrixElement::Koef(x) => match another {
                MatrixElement::Koef(y) => *x / *y,
                MatrixElement::Coordinate(_) => {
                    panic!("invalid case");
                }
            },
            MatrixElement::Coordinate(_) => {
                panic!("Invalid case");
            }
        }
    }

    fn add(&self, another: &MatrixElement) -> Self {
        match &self {
            MatrixElement::Koef(x) => match another {
                MatrixElement::Koef(y) => MatrixElement::Koef(x + y),
                MatrixElement::Coordinate(_) => {
                    panic!("Invalid case");
                }
            },
            MatrixElement::Coordinate((y, x)) => match another {
                MatrixElement::Koef(_) => {
                    panic!("Invalid case");
                }
                MatrixElement::Coordinate((yprim, xprim)) => {
                    MatrixElement::Coordinate((y + yprim, x + xprim))
                }
            },
        }
    }
}

impl PartialEq for MatrixElement {
    fn eq(&self, other: &Self) -> bool {
        match &self {
            MatrixElement::Koef(x) => match other {
                MatrixElement::Koef(y) => x == y,
                MatrixElement::Coordinate(_) => false,
            },
            MatrixElement::Coordinate((y, x)) => match other {
                MatrixElement::Koef(_) => false,
                MatrixElement::Coordinate((y1, x1)) => y1 == y && x1 == x,
            },
        }
    }
}

fn debug_row(row: &Vec<MatrixElement>, reverse_lookup: &HashMap<usize, String>) {
    let mut first_col = true;
    for i in 0..row.len() - 1 {
        if row[i] == MatrixElement::Koef(0f64) {
            continue;
        }
        let var_name = &reverse_lookup[&i];
        if first_col {
            first_col = false;
            print!("{}*{} ", row[i].to_str() ,var_name);
        } else {
            print!("+{}*{} ", row[i].to_str() ,var_name);
        }
    }
    println!(" = {}", row[row.len() - 1].to_str());
}
fn debug_matrix(mat: &Vec<Vec<MatrixElement>>, reverse_lookup: &HashMap<usize, String>) {
    for i in 0..mat.len() {
        let row = &mat[i];
        debug_row(row, reverse_lookup);
    }
    println!("********************************************************************");
}

fn prepare_matrix(commands: &Vec<Command>, size: usize) -> HashMap<String, (f64, f64)> {
    let mut lookup: HashMap<String, usize> = HashMap::new();
    let mut reverse_lookup: HashMap<usize, String> = HashMap::new();
    let mut matrix: Vec<Vec<MatrixElement>> =
        vec![vec![MatrixElement::Koef(0f64); size + 1]; commands.len()]; //+1 extended gauss matrix, store the results
    //let mut results = vec![(0i128, 0i128); commands.len()];
    let mut counter: usize = usize::MAX;
    let mut command_counter = 0usize;
    // let mut solved_vals: HashMap<usize, (i128, i128)> = HashMap::new();
    for c in commands {
        let row = &mut matrix[command_counter];
        match c {
            Between(a, b, c) => {
                let a_coor = get_var(a, &mut lookup, &mut reverse_lookup, &mut counter);
                let b_coor = get_var(b, &mut lookup, &mut reverse_lookup, &mut counter);
                let c_coor = get_var(c, &mut lookup, &mut reverse_lookup, &mut counter);
                row[a_coor] = MatrixElement::Koef(-2f64);
                row[b_coor] = MatrixElement::Koef(1f64);
                row[c_coor] = MatrixElement::Koef(1f64);
                row[size] = MatrixElement::Coordinate((0f64, 0f64));
                // a = b/2 +c/2 => -2a + b + c = (0,0)
            }
            From(a, y, x, b) => {
                let a_coor = get_var(a, &mut lookup, &mut reverse_lookup, &mut counter);
                let b_coor = get_var(b, &mut lookup, &mut reverse_lookup, &mut counter);
                row[a_coor] = MatrixElement::Koef(1f64);
                row[b_coor] = MatrixElement::Koef(-1f64);
                row[size] = MatrixElement::Coordinate((*y as f64, *x as f64));
                // "a is y,x from b": a = b + (y,x) => a - b = (y,x)
            }
            At(a, y, x) => {
                let a_coor = get_var(a, &mut lookup, &mut reverse_lookup, &mut counter);
                row[a_coor] = MatrixElement::Koef(1f64);
                row[size] = MatrixElement::Coordinate((*y as f64, *x as f64));
            }
            Command::Invalid => {
                row[size] = MatrixElement::Coordinate((0f64, 0f64));
            }
        }
        command_counter = command_counter + 1;
    }

    // Gauss-Jordan elimination with partial pivoting, done on the current matrix
    let rows = matrix.len();
    let mut solved: HashMap<String, (f64, f64)> = HashMap::new();
    let mut pivot_row = 0usize;
    let mut pivot_cols: Vec<usize> = Vec::new();
    for col in 0..size {
        if pivot_row >= rows {
            break;
        }
        // pick the row with the largest |coefficient| in this column
        let best = (pivot_row..rows)
            .max_by(|&a, &b| {
                matrix[a][col]
                    .koef_value()
                    .abs()
                    .partial_cmp(&matrix[b][col].koef_value().abs())
                    .unwrap()
            })
            .unwrap();
        if matrix[best][col].is_zero() {
            continue; // no pivot in this column: variable is undetermined
        }
        matrix.swap(pivot_row, best);

        // normalize the pivot row so the pivot becomes 1
        let inv = 1f64 / matrix[pivot_row][col].koef_value();
        for l in col..=size {
            matrix[pivot_row][l] = matrix[pivot_row][l].mul(inv);
        }
        matrix[pivot_row][col] = MatrixElement::Koef(1f64);

        // eliminate this column from every other row: r_j -= a_jc * r_pivot
        let p_row = matrix[pivot_row].clone();
        for j in 0..rows {
            if j == pivot_row || matrix[j][col].is_zero() {
                continue;
            }
            let f = matrix[j][col].koef_value();
            for l in col..=size {
                matrix[j][l] = matrix[j][l].add(&p_row[l].mul(-f));
            }
            matrix[j][col] = MatrixElement::Koef(0f64);
        }
        pivot_cols.push(col);
        pivot_row += 1;
    }

    // remaining rows must be 0 = 0, otherwise the system is inconsistent
    for j in pivot_row..rows {
        if !matrix[j][size].is_zero() {
            println!("Inconsistent row: {}", matrix[j][size].to_str());
        }
    }

    for (r, &col) in pivot_cols.iter().enumerate() {
        // a pivot row is a solution only if no free variable remains in it
        let free = (col + 1..size).any(|l| !matrix[r][l].is_zero());
        if free {
            continue;
        }
        if let MatrixElement::Coordinate(v) = matrix[r][size] {
            solved.insert(reverse_lookup[&col].clone(), v);
        }
    }
    solved
}

pub fn solve() {
    let lines = read_file("day_7.txt");
    let _commands: HashSet<Command> = lines.iter().map(|s| parse_regex(s)).collect();
    let l = &_commands.len();
    // let commands = filter_dangling(_commands);
    let commands = _commands;
    println!("{}->{}", l, commands.len());
    let target = "X";
    // println!("{}", midway(456,464));
    // println!("{:?}", start);
    //println!("{:#?}", commands);
    //let calc = calc(start.clone(), &commands, &mut vec![start]);
    //println!("calculated={:?}", calc);
    //println!("{:?}", calc_coor_val("X", &commands, &mut vec![]))

    //  let x = iterate_over_vec(&commands, &HashMap::new(), "X");
    // println!("Got the coordinates {:?}", x);
    let graph = build_graph(target, &commands);
    let mut filtered: Vec<Command> = Vec::new();
    for g in graph.values().clone() {
        filtered.extend(g.clone());
    }
    //  let x = iterate_over_vec(&filtered, &HashMap::new(), "X");
    // println!("Got the coordinates {:?}", x);
    // println!("{:?}", count_variables(&filtered));
    // the same command is collected once per variable it touches: dedupe
    let filtered: Vec<Command> = filtered
        .into_iter()
        .collect::<HashSet<Command>>()
        .into_iter()
        .collect();
    let solved = prepare_matrix(&filtered, count_variables(&filtered));
    match solved.get(target) {
        Some((y, x)) => println!("{} = {},{}", target, y.round(), x.round()),
        None => println!("{} could not be determined", target),
    }
}
