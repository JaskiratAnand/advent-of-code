use std::collections::HashMap;

const PATH_LEN: usize = 6;

fn waypoint_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    }
}

fn main() {
    let instructions = include_str!("program.txt").trim().chars();

    let mut dist = 0;
    let mut current_idx = 0;

    let mut freq_map: HashMap<char, usize> = HashMap::new();

    for i in instructions {
        let new_idx = waypoint_index(i);

        let travelled = if new_idx > current_idx {
            new_idx - current_idx
        } else {
            PATH_LEN - current_idx + new_idx
        };

        dist += travelled;
        current_idx = new_idx;

        *freq_map.entry(i).or_insert(0) += 1;
    }

    println!("distance travelled: {}", dist);

    println!("{:?}", freq_map);
    let rearranged_dist: usize = (freq_map.get(&'r').copied().unwrap_or(0) * 6)
        + 5
        + ((freq_map.get(&'v').copied().unwrap_or(0) - 1) * 6)
        + 4
        + ((freq_map.get(&'g').copied().unwrap_or(0) - 1) * 6)
        + 5
        + ((freq_map.get(&'y').copied().unwrap_or(0) - 1) * 6)
        + 5
        + ((freq_map.get(&'o').copied().unwrap_or(0) - 1) * 6);

    println!("{}", rearranged_dist);
}
