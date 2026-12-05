use std::collections::{BTreeSet, HashSet};
use std::str::FromStr;

#[derive(Debug)]
enum Operation {
    Digit(u64),
    Mul(u64),
    Div(u64),
    Conv(u64, u64),
    Oct,
    Backspace,
}

fn to_octal_number(num: &str) -> String {
    let octal_num: u64 = num.parse().unwrap();
    format!("{:o}", octal_num)
}

fn is_allowed(num: &str, op: &Operation) -> bool {
    if num == "0" {
        return if let Operation::Digit(_) = op {
            true
        } else {
            false
        };
    }
    true
}

fn operation(num: &str, op: &Operation) -> String {
    match op {
        Operation::Digit(d) => {
            if num == "0" {
                d.to_string()
            } else {
                num.to_string() + &d.to_string()
            }
        }
        Operation::Mul(d) => {
            let mut _num = u64::from_str(num).unwrap();
            _num = _num * d;
            _num.to_string()
        }
        Operation::Div(d) => {
            let mut _num = u64::from_str(num).unwrap();
            _num = _num / d;
            _num.to_string()
        }
        Operation::Conv(a, b) => {
            let c1 = char::from_digit(*a as u32, 10).unwrap();
            let c2 = char::from_digit(*b as u32, 10).unwrap();
            let mut dc: Vec<char> = num.chars().collect();
            for i in 0..dc.len() {
                if dc[i] == c1 {
                    dc[i] = c2
                }
            }
            dc.iter().collect::<String>()
        }
        Operation::Oct => to_octal_number(num),
        Operation::Backspace => {
            let len = num.len();
            if len == 1 {
                "0".to_string()
            } else {
                (num[..len - 1]).to_string()
            }
        }
    }
}

fn perform_operation_set(input: &str, operations: &Vec<Operation>) -> HashSet<String> {
    let mut rez: HashSet<String> = HashSet::new();
    for op in operations {
        // if !is_allowed(&input, op) {
        //     continue;
        // }
        let c = operation(&input, &op);
        rez.insert(c);
    }
    rez
}

fn perform_operations(operations: &Vec<Operation>) {
    let mut num = "0".to_string();
    let num_operations = 3;
    let mut rez: BTreeSet<String> = BTreeSet::new();
    let mut op_rez: BTreeSet<String> = BTreeSet::new();
    op_rez.insert("0".to_string());
    for i in 0..num_operations {
        for n in &op_rez {
            let os = perform_operation_set(n, &operations);
            rez.extend(os);
        }
        op_rez = rez.clone();
    }
    let mut num_rezult: Vec<u64> = rez.iter().map(|x| x.parse::<u64>().unwrap()).collect();
    num_rezult.sort();
    let sum: u64 = num_rezult.iter().sum();
    println!("{:#?}, sum {}", num_rezult, sum);
}

fn perform_unlimited_operations(operations: &Vec<Operation>) {
    let mut num = "0".to_string();
    let max_digits = 4;
    let mut rez: BTreeSet<String> = BTreeSet::new();
    let mut op_rez: BTreeSet<String> = BTreeSet::new();
    op_rez.insert("0".to_string());
    loop {
        let old_len = rez.len();
        for n in &op_rez {
            let mut os = perform_operation_set(n, &operations);
            os = os.into_iter().filter(|s| s.len() <= max_digits).collect();
            rez.extend(os);
        }
        op_rez = rez.clone();
        if rez.len() == old_len {
            break;
        }
    }
    let mut num_rezult: Vec<u64> = rez.iter().map(|x| x.parse::<u64>().unwrap()).collect();
    num_rezult.sort();
    let sum: u64 = num_rezult.iter().sum();
    println!("{:#?}, sum {}", num_rezult, sum);
}

pub fn solve() {
    // let operations = vec![
    //     Operation::Digit(9),
    //     Operation::Mul(9),
    //     Operation::Div(2),
    //     Operation::Conv(1, 9),
    //     Operation::Backspace,
    //     Operation::Oct,
    // ];
    let operations = vec![
        Operation::Oct,
        Operation::Mul(7),
        Operation::Digit(4),
        Operation::Conv(0, 3),
        Operation::Digit(9),
        Operation::Mul(6),
        Operation::Conv(1, 9),
        Operation::Div(3),
        Operation::Backspace,
    ];
    perform_operations(&operations);
}

pub fn solve_four_dig() {
    // let operations = vec![
    //     Operation::Digit(9),
    //     Operation::Mul(9),
    //     Operation::Div(2),
    //     Operation::Conv(1, 9),
    //     Operation::Backspace,
    //     Operation::Oct,
    // ];
    let operations = vec![
        Operation::Oct,
        Operation::Mul(7),
        Operation::Digit(4),
        Operation::Conv(0, 3),
        Operation::Digit(9),
        Operation::Mul(6),
        Operation::Conv(1, 9),
        Operation::Div(3),
        Operation::Backspace,
    ];
    perform_unlimited_operations(&operations);
}
