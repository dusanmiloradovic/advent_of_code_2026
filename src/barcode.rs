use crate::utils::read_file;

fn compare_samples(sample1: &Vec<char>, sample2: &Vec<char>) -> bool {
    //sample 2 always same lenght or shorter than sample 1
    let l = sample2.len();
    for i in 0..l {
        if sample1[i] == '?' || sample2[i] == '?' {
            continue;
        }
        if sample1[i] != sample2[i] {
            return false;
        }
    }
    true
}

fn fill_sample(sample1: &mut Vec<char>, sample2: &Vec<char>) {
    let l = sample2.len();
    for i in 0..l {
        if sample1[i] == '?' && sample2[i] != '?' {
            sample1[i] = sample2[i];
        }
    }
}

fn line_cost(barcode: &str) -> usize {
    for i in 1..barcode.len() {
        let mut sample: Vec<char> = barcode[0..i].chars().collect();
        let mut satisfied = true;
        let mut pointer = i;
        while pointer < barcode.len() {
            let mut right_bound = pointer + i;
            if right_bound > barcode.len() {
                right_bound = barcode.len();
            }

            let next_sample = barcode[pointer..right_bound].chars().collect();
            if !compare_samples(&sample, &next_sample) {
                satisfied = false;
                break;
            }
            fill_sample(&mut sample, &next_sample);
            pointer = pointer + i;
        }
        if satisfied {
            println!("line = {}, cost={}", &barcode, i);
            return i;
        }
    }
    barcode.len()
}

pub fn solve() {
    let lines = read_file("day_4.txt");
    let mut cost = 0;
    for l in lines {
        cost = cost + line_cost(&l);
    }
    println!("Cost = {}", cost);
}

pub fn solve_big(){
    let lines = read_file("day_4.txt");
    let l = lines.concat();
    let cost = line_cost(&l);
    println!("Cost = {}", cost);
}
