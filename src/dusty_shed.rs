use crate::utils;
use std::collections::{BTreeMap, HashMap, VecDeque};

pub fn result() {
    let mut num_vec = utils::get_vec__num_from_file("input_day_1_2.txt");
   // num_vec.sort();
   // println!("{:?}", num_vec);

    let mut sm:HashMap<i32,u32> =  HashMap::new();

    for i in 0..num_vec.len(){
        let curr = num_vec[i];
        if let Some(cnt) = sm.get(&curr){
            sm.insert(curr, cnt+1);
        }else{
          //  println!("Starting with {}",curr);
            sm.insert(curr,1);
        }
    }

    let mut b: BTreeMap<u32,Vec<i32>> = BTreeMap::new();
    for k in sm.keys(){
       let v = sm[k];
        if let Some(vv) = b.get(&v){
            let mut vvv=vv.clone();
            vvv.push(*k);
            b.insert(v,vvv);
        }else{
            b.insert(v,vec![*k]);
        }
    }

    let mut bk:Vec<&u32> = b.keys().collect::<Vec<&u32>>();
    bk.sort_by(|a, b| b.cmp(a));


    println!("{:#?}",b);
    println!("{}",596*133*839);

    println!("used {}={:?}, {}={:?}, {}={:?}",bk[0], b[bk[0]], bk[1], b[bk[1]],bk[2], b[bk[2]] );

    let mut bk = b.keys().collect::<Vec<&u32>>();
    bk.sort();
    println!("used {}={:?}, {}={:?}, {}={:?}",bk[0], b[bk[0]], bk[1], b[bk[1]],bk[2], b[bk[2]] );

    println!("{}",347*803*690);





}
