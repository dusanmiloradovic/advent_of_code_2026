use std::collections::BTreeMap;

fn distances(v: &[usize]) -> Vec<usize> {
    let mut ret = Vec::new();
    for i in 1..v.len() {
        ret.push(v[i] - v[i - 1]);
    }
    ret
}
pub fn solve() {
    // Seed: hgvrmpqj
    // Password start: 1557
    // Password length: 16
    // let seed = "abcde";
    // let password_start: usize = 60;
    // let password_len: usize = 8;
    let seed = "hgvrmpqj";
    let password_start: usize = 1557;
    let password_len: usize = 16;

    let mut pass_base = seed.to_string();
    let mut i = 0usize;

    let mut repeating_sequences: BTreeMap<String, Vec<usize>> = BTreeMap::new();

    while pass_base.len() < 100000 {
        let extension = &pass_base[i..2 * i + 1].to_string();
        for j in (i..2 * i + 1).rev() {
            let c = pass_base[j..j + 1].to_string();
            pass_base.push_str(&c);
            if pass_base.len() >= password_len {
                repeating_sequences.insert(pass_base.clone(), vec![0]);
            }
        }
        // println!("{}",pass_base);
        i = i + 1;
    }

    for j in 1..pass_base.len() {
        let mut lng = password_len;
        while j + lng < password_len {
            let s = pass_base[j..j + lng].to_string();
            if let Some(v) = repeating_sequences.get_mut(&s) {
                v.push(j);
            } else {
                repeating_sequences.insert(s, vec![j]);
            }
            lng += 1;
        }
    }

    for k in repeating_sequences.keys() {
        let v = &repeating_sequences[k];
        // if v.len() == 1{
        //     continue;
        // }
        println!("{} , {:?}", k, v);
    }
}

pub fn solve_steps() {
    // let seed = "abcde";
    // let password_start: usize = 100000000000060usize;
    // let password_len: usize = 8;
    let seed = "hgvrmpqj";
    let password_len: usize = 16;
    let password_start = 100000000000000 + 1557;
    let mut i = 0;
    let mut len = seed.len();
    let mut prev_len = len;
    let mut prev_i = i;
    while len <= password_start {
        if (len < 100) {
            println!("{} {}", i, len);
        }
        prev_i = i;
        prev_len = len;
        i += 1;
        len = len + i;
        // println!("{}..{}",i, len);
    }
    println!("{}..{}", prev_i, prev_len);
    println!("{}..{}", i, len);

    //let seek_len = i;

    let mut pass_base = seed.to_string();
    let mut ii = 0usize;

    while pass_base.len() <= i * 2 {
        //it is starting from seek_len
        // from n..2n
        for j in (ii..2 * ii + 1).rev() {
            let c = pass_base[j..j + 1].to_string();
            pass_base.push_str(&c);
        }
        // println!("{}",pass_base);
        if pass_base.len() < 100 {
            println!("len = {}", pass_base.len());
        }
        ii = ii + 1;
    }

    //let new_str: String = pass_base.chars().rev().collect();
    let t = password_start - 1 - prev_len;

    // let st = 2 * i - start_seek;
    // let rez = &pass_base[st..st + password_len];
    let s = i - 1;
    let st = 2 * s - t;
    let mut res: String = "".to_string();
    for k in 0..password_len {
        let i = 2 * s - t - k;
        res.push_str(&pass_base[i..i + 1]);
    }
    // let pass_base_rev:String=pass_base.chars().rev().collect();

    println!("rezult = {}", res);
    //edebcaac
}
