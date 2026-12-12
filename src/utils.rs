use std::fs::read_to_string;

pub fn read_file(file_name: &str) -> Vec<String> {
    read_to_string(file_name)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

pub fn read_file_to_char_matrix(file_name: &str) -> Vec<Vec<char>> {
    let mut ret = Vec::new();
    let lines = read_file(file_name);
    for l in lines {
        ret.push(l.chars().collect());
    }
    ret
}

pub fn get_vec__num_from_file(file_name: &str) -> Vec<i32> {
    read_file(file_name)
        .iter()
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

pub fn read_file_to_chars(file_name: &str) -> Vec<char> {
    let str = read_to_string(file_name).unwrap();
    let chrs: Vec<char> = str.chars().collect();
    chrs[..chrs.len() - 1].to_vec()
}

pub struct BooleanMatrixImpl {
    data: Vec<Vec<bool>>,
    pub(crate) width: usize,
    pub(crate) height: usize,
}
pub trait BooleanMatrix {
    fn get(&self, i: usize, j: usize) -> bool;
    fn set(&mut self, i: usize, j: usize, val: bool);
    fn new(width: usize, height: usize) -> Self;
}

impl BooleanMatrix for BooleanMatrixImpl {
    fn get(&self, i: usize, j: usize) -> bool {
        self.data[i][j]
    }

    fn set(&mut self, i: usize, j: usize, val: bool) {
        let row = &mut self.data[i];
        row[j] = val;
    }

    fn new(width: usize, height: usize) -> Self {
        let row_temp = vec![false; width];
        let data = vec![row_temp; height];
        BooleanMatrixImpl {
            data,
            width,
            height,
        }
    }
}

pub fn get_boolean_matrix(file_name: &str) -> BooleanMatrixImpl {
    let lines = read_file(file_name);
    let height = lines.len();
    let width = lines[0].len();
    let mut matrix = BooleanMatrixImpl::new(width, height);
    for i in 0..height {
        let line = &lines[i];
        for j in 0..width {
            let lc: Vec<char> = line.chars().collect();
            if lc[j] == '#' {
                matrix.set(i, j, true);
            }
        }
    }
    matrix
}

pub fn gcd(mut a: i128, mut b: i128) -> i128 {
    while b != 0 {
        let temp = b;
        b = a % b;
        a = temp;
    }
    a
}

pub fn lcm(a: i128, b: i128) -> i128 {
    if a == 0 || b == 0 {
        return 0;
    }
    (a / gcd(a, b)) * b
}
