use crate::utils::read_file_to_char_matrix;
use std::collections::VecDeque;

trait Field {
    fn is_block(&self) -> bool;
    fn connects_right(&self) -> bool;
    fn connects_left(&self) -> bool;
    fn connect_up(&self) -> bool;
    fn connects_down(&self) -> bool;
}
impl Field for char {
    fn is_block(&self) -> bool {
        *self == '#'
    }

    fn connects_right(&self) -> bool {
        *self == '-' || *self == 'L' || *self == 'F'
    }

    fn connects_left(&self) -> bool {
        *self == '-' || *self == 'J' || *self == '7'
    }

    fn connect_up(&self) -> bool {
        *self == '|' || *self == 'L' || *self == 'J'
    }

    fn connects_down(&self) -> bool {
        *self == '|' || *self == 'F' || *self == '7'
    }
}

pub fn solve() {
    let mut matrix = read_file_to_char_matrix("day_9_test.txt");
    let height = matrix.len();
    let width = matrix[0].len();
    matrix[0][0] = 'F';
    matrix[0][width - 1] = '7';
    matrix[height - 1][0] = 'L';
    matrix[height - 1][width - 1] = 'J';
    let mut bfs: VecDeque<(usize, usize)> = VecDeque::new();
    for i in 0..height {
        for j in 0..width {
            let c = matrix[i][j];
            if c != '.' {
                bfs.push_back((i, j));
            }
        }
    }
    while !bfs.is_empty() {
        let (i, j) = bfs.pop_front().unwrap();
        let c = matrix[i][j]; // in bfs, should not be empty(.)
        let mut l = '0'; //empty
        let mut r = '0';
        let mut u = '0';
        let mut d = '0';
        if j < width - 1 {
            r = matrix[i][j + 1];
        }
        if j > 0 {
            l = matrix[i][j - 1];
        }
        if i > 0 {
            u = matrix[i - 1][j];
        }
        if i < height - 1 {
            d = matrix[i + 1][j];
        }
    }
}
