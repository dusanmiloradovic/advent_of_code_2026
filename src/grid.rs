use crate::utils::read_file;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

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

fn find_edge(
    graph: &HashMap<usize, BTreeSet<usize>>,
    from: usize,
    to: usize,
    already_passed: HashSet<usize>,
) -> Vec<Vec<usize>> {
    // println!("from {}, to {}", from, to);
    let mut rez: Vec<Vec<usize>> = Vec::new();

    let mut curr = from;

    let potential_nodes = &graph[&curr];
    for p in potential_nodes {
        let nodes = &graph[&p];
        if nodes.contains(&to) {
            return vec![vec![*p, to]];
        }
        if nodes.len() == 3 {
            let mut _nodes = nodes.clone();
            _nodes.remove(&curr);
            for _n in _nodes {
                if already_passed.contains(&_n) {
                    continue;
                }
                let mut _ap = already_passed.clone();
                _ap.insert(_n);
                _ap.insert(from);
                let mut _vecs = find_edge(&graph, _n, to, _ap);
                for v in &mut _vecs {
                    v.insert(0, *p);
                }
                rez.extend(_vecs.clone());
            }
        }
    }
    rez
}

fn bfs(graph: &HashMap<usize, BTreeSet<usize>>, start_node: usize) -> Vec<usize> {
    let mut visited: Vec<usize> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let curr = start_node;
    // visited.push(curr);
    stack.push(curr);
    //let mut rez: Vec<Vec<usize>> = vec![vec![from]];
    let mut arr_distances = vec![vec![0usize; 1682]; 1682];

    while stack.len() > 0 {
        let curr = stack.pop().unwrap();
        //println!("visited {:?}", visited);
        visited.push(curr);
        let possible = graph.get(&curr);
        if possible.is_none() {
            return visited.clone();
        }
        // println!(
        //     "For curr={}, possible={:?}, len={}",
        //     curr,
        //     possible,
        //     possible.len()
        // );

        let p: BTreeSet<usize> = possible
            .unwrap()
            .into_iter()
            .filter(|c| !visited.contains(c))
            .map(|c| *c)
            .collect();
        // let mut mv: Vec<Vec<usize>> = Vec::new();
        // for r in &rez {
        //     for _p in &p {
        //         let mut nv = r.clone();
        //         nv.push(*_p);
        //         mv.push(nv);
        //     }
        // }
        // rez = mv;
        stack.extend(p);
    }
    visited
    //rez.into_iter().filter(|c| c.contains(&to)).collect()
}

pub fn solve_coordinates() {
    let mut graph = get_graph();
    let mut vertices: HashMap<usize, BTreeSet<usize>> = HashMap::new();
    let mut potential_edges: HashMap<usize, BTreeSet<usize>> = HashMap::new();
    for k in graph.keys() {
        let v = &graph[k];
        //  println!("k={} v={:?}", k, v);
        if v.len() == 2 {
            vertices.insert(*k, v.clone());
        }
    }

    for k in graph.keys() {
        let v = &mut graph[k].clone();
        if v.len() != 3 {
            continue;
        }
        potential_edges.insert(*k, v.clone());
    }
    // println!(
    //     "{:?} {:?} len={}",
    //     vertices,
    //     potential_edges,
    //     potential_edges.len()
    // );

    let mut pot_edges_nodes: BTreeSet<usize> =
        potential_edges.keys().into_iter().cloned().collect();
    let vert_nodes: Vec<usize> = vertices.keys().into_iter().cloned().collect();
    pot_edges_nodes.extend(vert_nodes);

    let mut npe: HashMap<usize, BTreeSet<usize>> = HashMap::new();
    for k in potential_edges.keys() {
        let mut v = potential_edges[&k].clone();
        v = v
            .intersection(&pot_edges_nodes)
            .into_iter()
            .copied()
            .collect();
        npe.insert(*k, v);
    }
    let potential_edges = npe;
    // println!(
    //     "{:?} {:?} len={}",
    //     vertices,
    //     potential_edges,
    //     potential_edges.len()
    // );
    // let b = vertices[&vk[0]].first().unwrap();
    // let edge = bfs(&potential_edges, *b);
    //
    // println!("{:?} {}", edge, edge.len());
    // println!("{:?}", vertices);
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

pub fn common_edge(graph: &BTreeMap<usize, BTreeSet<usize>>,
                   passed: &Vec<usize>,v1:usize,v2:usize)->usize{
    let n1 = graph[&v1].clone();
    let n2 =graph[&v2].clone();
    let mut common: BTreeSet<usize> = n1.intersection(&n2).copied().collect();
    common.retain(|x|!passed.contains(x));
    if common.len()!=1{
        println!("{:?}",common);
        panic!("This shouldn't happen");
    }
    common.first().unwrap().clone()
}

fn get_edge_inner_value(graph:&BTreeMap<usize,BTreeSet<usize>>,matrix: &mut [[usize;41];41], already_passed: &mut Vec<usize>, y:usize,x:usize)->usize{
    let val = &matrix[y][x];
    let mut neighbours = graph[&val].clone();
    neighbours.retain(|x| !already_passed.contains(x));
    if neighbours.len()!=1{
        println!("{:?}", neighbours);
        panic!("This shouldn't happen");
    }
    let _v = neighbours.first().unwrap();
    already_passed.push(*_v);
    *_v
}
fn ripple_fill(graph:&BTreeMap<usize,BTreeSet<usize>>,matrix: &mut [[usize;41];41], already_passed: &mut Vec<usize>) {
    let mut radius = 1;
    let center = 21;
    while radius<21{
        let edge_size = radius *2 +1;
        let hor_edge_start_x:usize = center-radius+1;//excluding left edge
        let hor_edge_end_x:usize = center+radius -1;//excuding right edge;
        let top_edge_y = center-radius;
        let bottom_edge_y = center+radius;
        for x in hor_edge_start_x..=hor_edge_end_x {
            let v = get_edge_inner_value(graph,matrix, already_passed, top_edge_y,x);
            matrix[top_edge_y-1][x]=v;

            let vv = get_edge_inner_value(graph,matrix, already_passed, bottom_edge_y,x);
            matrix[bottom_edge_y+1][x] =vv;
        }
        let h_tle = common_edge(&graph, already_passed, matrix[top_edge_y][hor_edge_start_x -1], matrix[top_edge_y-1][hor_edge_start_x]);
        let h_ble = common_edge(&graph, already_passed, matrix[bottom_edge_y][hor_edge_start_x -1], matrix[bottom_edge_y+1][hor_edge_start_x]);
        let h_tre = common_edge(&graph, already_passed, matrix[top_edge_y][hor_edge_end_x +1], matrix[top_edge_y-1][hor_edge_end_x]);
        let h_bre = common_edge(&graph, already_passed, matrix[bottom_edge_y][hor_edge_end_x +1], matrix[bottom_edge_y+1][hor_edge_end_x]);
        matrix[top_edge_y-1][hor_edge_start_x-1] = h_tle;
        matrix[bottom_edge_y+1][hor_edge_start_x-1] =h_ble;
        matrix[top_edge_y-1][hor_edge_end_x+1] = h_tre;
        matrix[bottom_edge_y+1][hor_edge_end_x+1] = h_bre;

        let ver_edge_start_y:usize = center-radius+1;//excluding left edge
        let ver_edge_end_y:usize = center+radius -1;//excuding right edge;
        let left_edge_x = center-radius;
        let right_edge_x = center+radius;
        for y in ver_edge_start_y..=ver_edge_end_y {
            let v = get_edge_inner_value(graph,matrix, already_passed, y,left_edge_x);
            matrix[y][left_edge_x-1]=v;

            let vv = get_edge_inner_value(graph,matrix, already_passed, y,right_edge_x);
            matrix[y][right_edge_x+1] =vv;
        }
        let v_tle = common_edge(&graph, already_passed, matrix[ver_edge_start_y][left_edge_x -1], matrix[ver_edge_start_y-1][left_edge_x]);

        let v_tre = common_edge(&graph, already_passed, matrix[top_edge_y][hor_edge_end_x +1], matrix[top_edge_y-1][hor_edge_end_x]);
        let v_bre = common_edge(&graph, already_passed, matrix[ver_edge_end_y][right_edge_x +1], matrix[ver_edge_end_y+1][right_edge_x]);

        matrix[top_edge_y-1][hor_edge_start_x-1] = h_tle;
        matrix[bottom_edge_y+1][hor_edge_start_x-1] =h_ble;
        matrix[top_edge_y-1][hor_edge_end_x+1] = h_tre;
        matrix[bottom_edge_y+1][hor_edge_end_x+1] = h_bre;
    }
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
    let already_passed: Vec<usize> = vec![1575, 31, 898, 116, 246, 161, 171, 363, 1585];
}
