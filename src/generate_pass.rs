use std::collections::{BTreeMap, BTreeSet};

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

    while pass_base.len() < 1000000000 {
        let extension = &pass_base[i..2 * i + 1].to_string();
        for j in (i..2 * i + 1).rev() {
            let c = pass_base[j..j + 1].to_string();
            pass_base.push_str(&c);
        }
       if pass_base.len()%2==0{
           let div = pass_base.len()/2;
           if pass_base[0..div] == pass_base[div..]{
               println!("breaks on {}",div);
           }
       }
        // println!("{}",pass_base);
        i = i + 1;
    }


}
