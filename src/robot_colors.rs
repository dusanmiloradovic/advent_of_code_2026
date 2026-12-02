use crate::utils::read_file_to_chars;
use std::collections::HashMap;

fn solve_path(test_path: &Vec<char>, distances: &HashMap<(char, char), usize>) -> usize {
    let mut current = 'r';
    let mut distance = 0;
    for j in 0..test_path.len() {
        let next = test_path[j];
        distance = distance + distances[&(current, next)];
        current = next;
    }
    distance
}

fn solve_max_path(
    test_path: &Vec<char>,
    distances_from_point: &HashMap<char, Vec<(usize, char)>>,
) -> (String, usize) {
    let mut freq_map: HashMap<char, usize> = HashMap::new();
    for i in 0..test_path.len() {
        let c = test_path[i];
        if let Some(l) = freq_map.get(&c) {
            freq_map.insert(c, l + 1);
        } else {
            freq_map.insert(c, 1);
        }
    }
    let mut curr = 'r'; //starting point
    let mut rez: Vec<char> = Vec::new();
    let mut distance = 0;
    let mut started:bool=false;
    while (!freq_map.is_empty()) {
        if let Some(cnt) = freq_map.remove(&curr) {
            // the longest way from one point is if we go to that same point again
            // so we just repeat cnt times
            for i in 0..cnt {
                rez.push(curr);
                distance = distance + 6; //max_distance
            }
            if !(!started && curr=='r'){
                distance = distance-6;// only if we have Rs in the sequence, we will count all of them, otherwise for all other cases there was transition to that letter, that doesn't count
            }
            started = true;
        }
        let distances = distances_from_point.get(&curr).unwrap();
        let found = distances.iter().find_map(|&(ddistance, dchar)| {
            if let Some(_) = freq_map.get(&dchar) {
                return Some((ddistance, dchar));
            } else {
                None
            }
        });
        if let Some((d, f)) = found {
            curr = f;
            distance = distance + d;
        } else {
            assert!(freq_map.is_empty())
        }
    }
    (rez.iter().collect(), distance)
}

pub fn solve() {
    let pattern_str = "roygbv";
    let pt_chars: Vec<char> = pattern_str.chars().collect();
    let mut distances: HashMap<(char, char), usize> = HashMap::new();
    let mut distances_from_point: HashMap<char, Vec<(usize, char)>> = HashMap::new(); //distances sorted from max dist to min
    for i in 0..pt_chars.len() {
        let mut point_dist: Vec<(usize, char)> = Vec::new();
        for j in 0..pt_chars.len() {
            if i < j {
                distances.insert((pt_chars[i], pt_chars[j]), j - i);
                point_dist.push((j - i, pt_chars[j]));
            } else {
                distances.insert((pt_chars[i], pt_chars[j]), pt_chars.iter().len() + j - i);
                point_dist.push((pt_chars.iter().len() + j - i, pt_chars[j]));
            }
        }
        point_dist.sort_by(|(a0, _), (a1, _)| a1.cmp(a0));
        distances_from_point.insert(pt_chars[i], point_dist);
    }

    let mut test_path: Vec<char> = "vbgyor".chars().collect();

    let chars_path = read_file_to_chars("day_2.txt");

    println!(
        "Distance {:?} {}",
        test_path,
        solve_path(&test_path, &distances)
    );
    test_path = "vvvvvv".chars().collect();
    println!(
        "Distance {:?} {}",
        test_path,
        solve_path(&test_path, &distances)
    );
    test_path = "roygbv".chars().collect();
    println!(
        "Distance {:?} {}",
        test_path,
        solve_path(&test_path, &distances)
    );
    test_path = chars_path.clone();
    println!("{:?}", test_path);
    println!(
        "Distance {:?} {}",
        test_path,
        solve_path(&test_path, &distances)
    );

    test_path = "rybryb".chars().collect();

    println!(
        "{:?} -> {}",
        test_path,
        solve_max_path(&test_path, &distances_from_point).1
    );

    test_path = "vrvbvg".chars().collect();

    println!(
        "{:?} -> {}",
        test_path,
        solve_max_path(&test_path, &distances_from_point).1
    );

    test_path = "groovyyoyo".chars().collect();

    println!(
        "{:?} -> {}",
        test_path,
        solve_max_path(&test_path, &distances_from_point).1
    );

    test_path = "roygbvroygbvroygbv".chars().collect();

    println!(
        "{:?} -> {}",
        test_path,
        solve_max_path(&test_path, &distances_from_point).1
    );

    test_path = chars_path;

    println!(
        "{:?} -> {}",
        test_path,
        solve_max_path(&test_path, &distances_from_point).1
    );
}
