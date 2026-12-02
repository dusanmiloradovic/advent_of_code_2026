use std::collections::HashMap;
use crate::utils::read_file_to_chars;

fn solve_path(test_path:&Vec<char>,distances:&HashMap<(char,char),usize>) -> usize{
    let mut current = 'r';
    let mut distance = 0;
    for j in 0..test_path.len(){
        let next = test_path[j];
        distance = distance + distances[&(current,next)];
        current = next;
    }
    distance
}
pub fn solve(){
    let pattern_str="roygbv";
    let pt_chars:Vec<char> = pattern_str.chars().collect();
    let mut distances :HashMap<(char,char),usize> = HashMap::new();
    for i in 0..pt_chars.len(){
        for j in 0..pt_chars.len(){
            if i<j{
                distances.insert((pt_chars[i],pt_chars[j]),j-i);
            } else{
                distances.insert((pt_chars[i],pt_chars[j]),pt_chars.iter().len()+j-i);
            }
        }
    }

    let mut test_path:Vec<char>="vbgyor".chars().collect();

    let chars_path=read_file_to_chars("day_2.txt");



    println!("Distance {:?} {}", test_path,solve_path(&test_path,&distances));
    test_path="vvvvvv".chars().collect();
    println!("Distance {:?} {}", test_path,solve_path(&test_path,&distances));
    test_path="roygbv".chars().collect();
    println!("Distance {:?} {}", test_path,solve_path(&test_path,&distances));
    test_path=chars_path;
    println!("{:?}",test_path);
    println!("Distance {:?} {}", test_path,solve_path(&test_path,&distances));
}