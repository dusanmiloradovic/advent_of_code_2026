use crate::utils::{BooleanMatrix, get_boolean_matrix};
use std::collections::HashSet;

#[derive(Hash, PartialEq, Eq, Debug)]
struct Square {
    corners: [(usize, usize); 4],
}

impl Square {
    fn new(mut corners: [(usize, usize); 4]) -> Self {
        corners.sort();
        Square { corners }
    }
}

pub fn solve() {
    let matrix = get_boolean_matrix("day_3.txt");
    let mut square_cnt = 0;
    for u in 0..matrix.height {
        for i in 0..matrix.width {
            if !matrix.get(u, i) {
                continue;
            }
            for j in i + 1..matrix.width {
                if j > matrix.height {
                    break;
                }
                let square_dim = j - i;
                if u + square_dim >= matrix.height {
                    break;
                }
                let top_right_corner = matrix.get(u, j);
                let bottom_left_corner = matrix.get(u + square_dim, i);
                let bottom_right_corner = matrix.get(u + square_dim, j);
                if top_right_corner && bottom_left_corner && bottom_right_corner {
                    square_cnt = square_cnt + 1;
                }
            }
        }
    }
    println!("Square count {}", square_cnt);
}

pub fn solve_skewed() {
    let mut squares: HashSet<Square> = HashSet::new();
    let matrix = get_boolean_matrix("day_3.txt");
    let mut square_cnt = 0;
    for u in 0..matrix.height {
        for i in 0..matrix.width {
            if !matrix.get(u, i) {
                continue;
            }
            for n in 1..matrix.width {
                //let n = j - i;

                for s in 0..n + 1 {
                    //sqew
                    // println!("Trying with u={}, i={} n={}, s={}", u, i, n, s);
                    let dns: i32 = n as i32 - s as i32;
                    let top_right_x = i as i32 + dns;
                    let top_right_y = u as i32 + s as i32;

                    let bottom_right_x = top_right_x - s as i32;
                    let bottom_right_y = top_right_y + dns;

                    let bottom_left_x = bottom_right_x - dns as i32;
                    let bottom_left_y = bottom_right_y - s as i32;
                    // println!(
                    //     "dns = {}, s ={}, top_right_x={}, top_right_y={}, bottom_right_x={}, bottom_right_y={}, bottom_left_x={}, bottom_left_y={}",
                    //     dns,
                    //     s,
                    //     top_right_x,
                    //     top_right_y,
                    //     bottom_right_x,
                    //     bottom_right_y,
                    //     bottom_left_x,
                    //     bottom_left_y
                    // );

                    if top_right_x >= matrix.width as i32
                        || top_right_y >= matrix.height as i32
                        || bottom_right_x >= matrix.width as i32
                        || bottom_right_y >= matrix.height as i32
                        || bottom_left_y >= matrix.height as i32
                        || bottom_left_x >= matrix.width as i32
                        || bottom_left_y < 0
                        || bottom_right_y < 0
                        || top_right_x < 0
                        || bottom_left_x < 0
                    {
                        continue;
                    }
                    if matrix.get(top_right_y as usize, top_right_x as usize)
                        && matrix.get(bottom_right_y as usize, bottom_right_x as usize)
                        && matrix.get(bottom_left_y as usize, bottom_left_x as usize)
                    {
                        squares.insert(Square::new([
                            (u, i),
                            (top_right_y as usize, top_right_x as usize),
                            (bottom_left_y as usize, bottom_left_x as usize),
                            (bottom_right_y as usize, bottom_right_x as usize),
                        ]));
                        //square_cnt += 1;
                        // println!("found");
                    }
                }
            }
        }
    }

    //println!("{:?}", squares);
    println!("Square count {}", squares.len());
}
