use crate::utils::{BooleanMatrix, get_boolean_matrix};

pub fn solve() {
    let matrix = get_boolean_matrix("day_3.txt");
    let mut square_cnt = 0;
    for u in 0..matrix.height {
        for i in 0..matrix.width {
            if !matrix.get(u, i) {
                continue;
            }
            for j in i+1..matrix.width {
                if j > matrix.height {
                    break;
                }
                let square_dim = j-i;
                if u+square_dim >= matrix.height{
                    break;
                }
                let top_right_corner = matrix.get(u,j);
                let bottom_left_corner = matrix.get(u+square_dim,i);
                let bottom_right_corner=matrix.get(u+square_dim,j);
                if top_right_corner && bottom_left_corner && bottom_right_corner {
                    square_cnt = square_cnt+1;
                }
            }
        }
    }
    println!("Square count {}", square_cnt);
}
