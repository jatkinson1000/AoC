use std::{collections::HashMap, fs, path::Path};

fn str2vec(str_in: &str) -> Vec<char> {
    // Split text into an iterator and then map to a vector
    let v1: Vec<char> = str_in.chars().collect();
    // println!("{v1:?}");

    return v1;
}

fn generate_mapping(seq: &str) -> HashMap<char, HashMap<char, i32>> {
    // Generate a set of distances that will be rotated through
    // TIL: seq.len() counts bytes! Use seq.chars().count()
    let mut dists: Vec<i32> = (1..=(seq.chars().count())).map(|a| a as i32).collect();

    let mut mapping = HashMap::new();

    // Cread a map to a map of char to dist
    for from in seq.chars() {
        // Perform an initial rotation so that self to self is max
        dists.rotate_right(1);
        // println!("{from:?}");

        let mut destination = HashMap::new();
        // TIL: This could be improved by dists.iter().zip(seq.chars())
        for (i, to) in seq.chars().enumerate() {
            // println!("  {to:?}");
            destination.insert(to, dists[i]);
        }
        mapping.insert(from, destination);
    }
    // println!("{mapping:?}");
    return mapping;
}

// TIL: put & in front of the type, not variable name!
// route: &Vec NOT &route: &Vec
// TIL: Use &[char] instead of &Vec<char> for more generality
fn part1(route: &[char], mapping: &HashMap<char, HashMap<char, i32>>) -> i32 {
    // For each pair in the sequence get the length and sum

    let mut part1: i32 = 0;

    for w in route.windows(2) {
        // println!("{w:?}");
        part1 += mapping
            .get(&w[0])
            .expect("Starting location not found!")
            .get(&w[1])
            .expect("Destination location not found!");
    }

    // println!("counts: {:?}", counts);

    return part1;
}

fn part2(nodes: &str, route: &[char], mapping: &HashMap<char, HashMap<char, i32>>) -> i32 {
    // Build the route by collecting all r, then all v, etc.
    // Then run part 1
    // Could probably do this all in one go, but get working before optimising!

    let mut node_vec: Vec<char> = nodes.chars().collect();
    node_vec.rotate_left(1);
    node_vec.reverse();

    let mut route_remapped: Vec<char> = Vec::new();

    for node in node_vec {
        // println!("node: {:?}", node);
        route_remapped.extend(route.iter().filter(|&&c| c == node));
        // println!("collected: {:?}", route_remapped);
    }

    // The above can reduce the number of passes to 1 by running once
    // over the route and collecting into bins, then gluing the bins
    // together. The above has to pass over route for every node type.
    // let mut grouped: HashMap<char, Vec<char>> = HashMap::new();
    // for &c in route {
    //     grouped.entry(c).or_default().push(c);
    // }
    // let route_remapped: Vec<char> = node_vec
    //     .iter()
    //     .flat_map(|n| grouped.get(n).into_iter().flatten().copied())
    //     .collect();

    let part2 = part1(&route_remapped, mapping);
    return part2;
}

fn main() {
    // Example
    // let str_in = String::from("roygbv");
    // let str_in = String::from("vbgyor");
    // let str_in = String::from("vvvvvv");
    // let str_in = String::from("groovyyoyo");
    // Real
    let file_path = Path::new("inputs/day2.txt");
    let str_in = fs::read_to_string(file_path).expect("Should have been able to read the file");

    let mut route = str2vec(str_in.trim_end());

    // Append an r as the starting point
    route.insert(0, 'r');

    let nodes: String = String::from("roygbv");

    let mapping = generate_mapping(&nodes);

    let part1_res = part1(&route, &mapping);
    println!("Part 1: {part1_res}");

    let part2_res = part2(&nodes, &route, &mapping);
    println!("Part 2: {part2_res}");
}
