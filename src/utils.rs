use std::fs::read_to_string;

pub fn read_file(file_name: &str) -> Vec<String> {
    read_to_string(file_name)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

pub fn get_vec__num_from_file(file_name: &str) -> Vec<i32> {
    read_file(file_name)
        .iter()
        .map(|line| line.parse::<i32>().unwrap())
        .collect()
}

pub fn read_file_to_chars(file_name: &str) -> Vec<char>{
    let str = read_to_string(file_name).unwrap();
    let chrs:Vec<char> = str.chars().collect();
    chrs[..chrs.len()-1].to_vec()
}