use std::fs;
use std::path::Path;

fn file2vec(file_path: &Path) -> Vec<i32> {
    let contents = fs::read_to_string(file_path).expect("Should have been able to read the file");

    // Split text file into an iterator and then map to a vector
    let v1: Vec<i32> = contents
        .lines()
        .map(|line| line.trim().parse::<i32>())
        .collect::<Result<Vec<i32>, _>>()
        .expect("Should have been able to parse an i32.");

    // println!("{v1:?}");

    return v1;
}

fn part1(v1: &[i32]) -> i32 {
    // Get maximum value from the list to set the count vector length
    let max_val = v1.iter().max().expect("Issues finding the maximum.");
    let mut counts = vec![0; (max_val + 1) as usize];

    for &val in v1 {
        counts[val as usize] += 1; // cast index to usize
    }
    // println!("counts: {:?}", counts);

    let mut indexed: Vec<(usize, i32)> = counts
        .iter()
        .enumerate() // (index, &value)
        .map(|(i, &v)| (i, v)) // (usize, i32), owned
        .collect(); // collect into a vector

    // TIL: use sort_by_key to avoid having to write the comparison by
    // hand:
    // indexed.sort_by(|a, b| b.1.cmp(&a.1));
    indexed.sort_by_key(|a| std::cmp::Reverse(a.1));

    // println!("indexed: {:?}", indexed);

    let part1: i32 = indexed[..3].iter().map(|&(k, _)| k as i32).product();

    // println!("part1: {:?}", part1);

    return part1;
}

fn part2(v1: &[i32]) -> i32 {
    // Get maximum value from the list to set the count vector length
    let max_val = v1.iter().max().copied().unwrap_or(0);
    let mut counts = vec![0; (max_val + 1) as usize];

    for &val in v1 {
        counts[val as usize] += 1; // cast index to usize
    }
    // println!("counts: {:?}", counts);

    let mut indexed: Vec<(usize, i32)> = counts
        .iter()
        .enumerate() // (index, &value)
        .filter(|&(_, &v)| v != 0) // filter out zero values
        .map(|(i, &v)| (i, v)) // (usize, i32), owned
        .collect(); // collect into a vector

    // indexed.sort_by(|a, b| b.1.cmp(&a.1));
    // indexed.reverse();
    // The above two lines can be done much more effectively
    indexed.sort_by_key(|a| a.1);

    // println!("indexed 2: {:?}", indexed);

    let part2: i32 = indexed[..3].iter().map(|&(k, _)| k as i32).product();

    return part2;
}

fn main() {
    // Example
    // let file_path = Path::new("inputs/day1.example");
    // Real
    let file_path = Path::new("inputs/day1.txt");

    let v1 = file2vec(file_path);

    let part1_res = part1(&v1);
    println!("Part 1: {part1_res}");

    let part2_res = part2(&v1);
    println!("Part 2: {part2_res}");
}
