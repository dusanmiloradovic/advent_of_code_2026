pub mod barcode;
pub mod dusty_shed;
pub mod grid;
pub mod microwave;
pub mod robot_colors;
pub mod shovel_map;
pub mod square_count;
pub mod utils;
pub mod generate_pass;
pub mod damaged_board;

fn main() {
    //dusty_shed::result();
    //robot_colors::solve();
    //square_count::solve();
    //square_count::solve_skewed();
    //barcode::solve_big();
    //microwave::solve();
    //microwave::solve_four_dig();
    //grid::solve();
    //grid::solve_coordinates();
    //grid::solve_with_distance_matrix();
    //grid::bottom_up();
    //shovel_map::solve();
   // generate_pass::solve_steps();
    damaged_board::solve();
}
