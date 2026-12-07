use crate::utils::read_file;
use std::collections::{BTreeMap, BTreeSet};

fn get_graph() -> BTreeMap<usize, BTreeSet<usize>> {
    let mut rez: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    let lines = read_file("day_6.txt");
    for l in lines {
        let p1 = l.find('-').unwrap();
        let n1 = &l[..p1];
        let n: usize = n1.parse().unwrap();
        let n2 = &l[p1 + 1..];
        let rr: Vec<usize> = n2
            .split(",")
            .into_iter()
            .map(|x| x.parse::<usize>().unwrap())
            .collect();
        for r in rr {
            if let Some(v) = rez.get_mut(&n) {
                v.insert(r);
            } else {
                let mut p: BTreeSet<usize> = BTreeSet::new();
                p.insert(r);
                rez.insert(n, p);
            }
            if let Some(v) = rez.get_mut(&r) {
                v.insert(n);
            } else {
                let mut p: BTreeSet<usize> = BTreeSet::new();
                p.insert(n);
                rez.insert(r, p);
            }
        }
    }
    rez
}
pub fn solve() {
    let mut graph = get_graph();
    let mut all: BTreeSet<usize> = graph.keys().copied().into_iter().collect();
    for k in graph.keys().into_iter() {
        let vals = &graph[k];
        all.extend(vals);
    }
    println!("{:?}", all);
    while graph.keys().len() > 1 {
        let mut nodes_to_eliminate: Vec<usize> = Vec::new();
        for k in graph.keys() {
            if graph.get(k).unwrap().len() < 4 {
                nodes_to_eliminate.push(*k);
            }
        }
        // println!("{:?}",nodes_to_eliminate);
        for n in nodes_to_eliminate {
            for gv in graph.values_mut() {
                gv.remove(&n);
            }
            graph.remove(&n);
        }
    }
    println!("{:?}", graph);
}

pub fn common_edges(
    graph: &BTreeMap<usize, BTreeSet<usize>>,
    passed: &Vec<usize>,
    edges: &Vec<usize>,
) {
    let mut edges = edges.clone();
    let mut potentials: Vec<BTreeSet<usize>> = Vec::new();
    for e in &edges {
        let g = &graph[&e];
        potentials.push(g.clone());
    }
    for i in 0..potentials.len() {
        for j in 1..potentials.len() {
            let common: BTreeSet<usize> = potentials[i]
                .intersection(&potentials[j])
                .copied()
                .collect();
            println!("{} {:?} {}", &edges[i], common, &edges[j]);
        }
    }
}

pub fn common_edge(
    graph: &BTreeMap<usize, BTreeSet<usize>>,
    passed: &Vec<usize>,
    v1: usize,
    v2: usize,
) -> usize {
    let n1 = graph[&v1].clone();
    let n2 = graph[&v2].clone();
    let mut common: BTreeSet<usize> = n1.intersection(&n2).copied().collect();
    common.retain(|x| !passed.contains(x));
    if common.len() != 1 {
        println!("{:?}", common);
        panic!("This shouldn't happen");
    }
    common.first().unwrap().clone()
}

fn get_edge_inner_value(
    graph: &BTreeMap<usize, BTreeSet<usize>>,
    matrix: &mut [[usize; 41]; 41],
    already_passed: &mut Vec<usize>,
    y: usize,
    x: usize,
) -> usize {
    let val = &matrix[y][x];
    // println!("Getting edge inner value for {}",val);
    let mut neighbours = graph[&val].clone();
    neighbours.retain(|x| !already_passed.contains(x));
    if neighbours.len() != 1 {
        println!("{:?},{},{}", neighbours, x, y);
        println!("{:?},{},{}", matrix, matrix.len(), matrix[0].len());
        panic!("This shouldn't happen");
    }
    let _v = neighbours.first().unwrap();
    already_passed.push(*_v);
    *_v
}
fn ripple_fill(
    graph: &BTreeMap<usize, BTreeSet<usize>>,
    matrix: &mut [[usize; 41]; 41],
    already_passed: &mut Vec<usize>,
) {
    let mut radius = 1;
    let center = 20;
    while radius < 20 {
        let edge_size = radius * 2 + 1;
        let hor_edge_start_x: usize = center - radius + 1; //excluding left edge
        let hor_edge_end_x: usize = center + radius - 1; //excuding right edge;
        let top_edge_y = center - radius;
        let bottom_edge_y = center + radius;
        for x in hor_edge_start_x..=hor_edge_end_x {
            let v = get_edge_inner_value(graph, matrix, already_passed, top_edge_y, x);
            matrix[top_edge_y - 1][x] = v;
            already_passed.push(v);

            let vv = get_edge_inner_value(graph, matrix, already_passed, bottom_edge_y, x);
            matrix[bottom_edge_y + 1][x] = vv;
            already_passed.push(vv);
        }
        let h_tle = common_edge(
            &graph,
            already_passed,
            matrix[top_edge_y][hor_edge_start_x - 1],
            matrix[top_edge_y - 1][hor_edge_start_x],
        );
        let h_ble = common_edge(
            &graph,
            already_passed,
            matrix[bottom_edge_y][hor_edge_start_x - 1],
            matrix[bottom_edge_y + 1][hor_edge_start_x],
        );
        let h_tre = common_edge(
            &graph,
            already_passed,
            matrix[top_edge_y][hor_edge_end_x + 1],
            matrix[top_edge_y - 1][hor_edge_end_x],
        );
        let h_bre = common_edge(
            &graph,
            already_passed,
            matrix[bottom_edge_y][hor_edge_end_x + 1],
            matrix[bottom_edge_y + 1][hor_edge_end_x],
        );
        matrix[top_edge_y - 1][hor_edge_start_x - 1] = h_tle;
        matrix[bottom_edge_y + 1][hor_edge_start_x - 1] = h_ble;
        matrix[top_edge_y - 1][hor_edge_end_x + 1] = h_tre;
        matrix[bottom_edge_y + 1][hor_edge_end_x + 1] = h_bre;
        already_passed.extend(vec![h_tle, h_ble, h_tre, h_bre]);

        let ver_edge_start_y: usize = center - radius + 1; //excluding left edge
        let ver_edge_end_y: usize = center + radius - 1; //excuding right edge;
        let left_edge_x = center - radius;
        let right_edge_x = center + radius;
        for y in ver_edge_start_y..=ver_edge_end_y {
            let v = get_edge_inner_value(graph, matrix, already_passed, y, left_edge_x);
            matrix[y][left_edge_x - 1] = v;
            already_passed.push(v);

            let vv = get_edge_inner_value(graph, matrix, already_passed, y, right_edge_x);
            matrix[y][right_edge_x + 1] = vv;
            already_passed.push(vv);
        }
        let v_tle = common_edge(
            &graph,
            already_passed,
            matrix[ver_edge_start_y][left_edge_x - 1],
            matrix[ver_edge_start_y - 1][left_edge_x],
        );
        let v_tre = common_edge(
            &graph,
            already_passed,
            matrix[ver_edge_start_y][right_edge_x + 1],
            matrix[ver_edge_start_y - 1][right_edge_x],
        );
        let v_ble = common_edge(
            &graph,
            already_passed,
            matrix[ver_edge_end_y][left_edge_x - 1],
            matrix[ver_edge_end_y + 1][left_edge_x],
        );
        let v_bre = common_edge(
            &graph,
            already_passed,
            matrix[ver_edge_end_y][right_edge_x + 1],
            matrix[ver_edge_end_y + 1][right_edge_x],
        );

        matrix[ver_edge_start_y - 1][left_edge_x - 1] = v_tle;
        matrix[ver_edge_end_y + 1][left_edge_x - 1] = v_ble;
        matrix[ver_edge_start_y - 1][right_edge_x + 1] = v_tre;
        matrix[ver_edge_end_y + 1][right_edge_x + 1] = v_bre;
        already_passed.extend(vec![v_tle, v_ble, v_tre, v_bre]);
        let tle = common_edge(&graph, &already_passed, v_tle, h_tle);
        let tre = common_edge(&graph, &already_passed, v_tre, h_tre);
        let ble = common_edge(&graph, &already_passed, v_ble, h_ble);
        let bre = common_edge(&graph, &already_passed, v_bre, h_bre);
        radius = radius + 1;
        matrix[center - radius][center - radius] = tle;
        matrix[center - radius][center + radius] = tre;
        matrix[center + radius][center - radius] = ble;
        matrix[center + radius][center + radius] = bre;
        already_passed.extend(vec![tle, ble, tre, bre]);
    }
}

fn transpose_matrix(matrix: &[[usize; 41]; 41]) -> [[usize; 41]; 41] {
    let mut new_matrix = [[0; 41]; 41];
    for i in 0..matrix.len() {
        for j in 0..matrix.len() {
            new_matrix[j][i] = matrix[i][j];
        }
    }
    new_matrix
}

fn rotate_rows(matrix: &[[usize; 41]; 41]) -> [[usize; 41]; 41] {
    let mut new_matrix = [[0; 41]; 41];
    for i in 0..matrix.len() {
        for j in 0..matrix.len() {
            new_matrix[i][j] = matrix[i][matrix.len()-1-j];
        }
    }
    new_matrix
}
fn rotate_matrix_clockwise(matrix: &[[usize; 41]; 41]) -> [[usize; 41]; 41] {
    rotate_rows(&transpose_matrix(&matrix))
}
fn find_coordinates(matrix: &[[usize; 41]; 41], v: usize) -> (usize, usize) {
    for i in 0..matrix.len() {
        for j in 0..matrix.len() {
            if v == matrix[i][j] {
                return (i, j);
            }
        }
    }
    (usize::MAX, usize::MAX) //no coordinates, error
}
pub fn bottom_up() {
    let graph = get_graph();
    let initial: usize = 246; //solution of the first part
    let mut edges: Vec<usize> = Vec::new();
    for i in graph.get(&initial).unwrap().into_iter() {
        edges.push(*i);
    }
    common_edges(&graph, &vec![initial], &edges);
    //by reading the above output, this is the starting matrix:
    let mut matrix = [[0usize; 41]; 41];
    matrix[19][19] = 1575;
    matrix[19][20] = 31;
    matrix[19][21] = 898;
    matrix[20][19] = 116;
    matrix[20][20] = 246;
    matrix[20][21] = 161;
    matrix[21][19] = 171;
    matrix[21][20] = 363;
    matrix[21][21] = 1585;
    let mut already_passed: Vec<usize> = vec![1575, 31, 898, 116, 246, 161, 171, 363, 1585];
    ripple_fill(&graph, &mut matrix, &mut already_passed);
   // println!("{:#?}", &matrix);
    println!("1 = {:?}", find_coordinates(&matrix,1));
    println!("2 = {:?}", find_coordinates(&matrix,2));
    println!("3 = {:?}", find_coordinates(&matrix,3));
    println!("2026 = {:?}", find_coordinates(&matrix,2026));
    println!("*************************");
    matrix = rotate_matrix_clockwise(&matrix);
   // println!("{:#?}", &matrix);
    println!("1 = {:?}", find_coordinates(&matrix,1));
    println!("2 = {:?}", find_coordinates(&matrix,2));
    println!("3 = {:?}", find_coordinates(&matrix,3));
    println!("2026 = {:?}", find_coordinates(&matrix,2026));
    println!("*************************");
    matrix = rotate_matrix_clockwise(&matrix);
    println!("1 = {:?}", find_coordinates(&matrix,1));
    println!("2 = {:?}", find_coordinates(&matrix,2));
    println!("3 = {:?}", find_coordinates(&matrix,3));
    println!("2026 = {:?}", find_coordinates(&matrix,2026));
}
