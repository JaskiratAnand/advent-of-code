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

fn step_distance(from: usize, to: usize) -> usize {
    if to > from {
        to - from
    } else {
        PATH_LEN - from + to
    }
}

fn main() {
    let instructions = include_str!("program.txt").trim().chars();

    let mut dist = 0;
    let mut current_idx = 0;

    let mut freq_map: HashMap<char, usize> = HashMap::new();

    for i in instructions {
        let new_idx = waypoint_index(i);
        dist += step_distance(current_idx, new_idx);
        current_idx = new_idx;

        *freq_map.entry(i).or_insert(0) += 1;
    }

    println!("distance travelled: {}", dist);

    //     println!("{:?}", freq_map);
    //
    //     let rearranged_dist: usize = (freq_map.get(&'r').copied().unwrap_or(0) * 6)
    //         + 5
    //         + ((freq_map.get(&'v').copied().unwrap_or(0) - 1) * 6)
    //         + 4
    //         + ((freq_map.get(&'g').copied().unwrap_or(0) - 1) * 6)
    //         + 5
    //         + ((freq_map.get(&'y').copied().unwrap_or(0) - 1) * 6)
    //         + 5
    //         + ((freq_map.get(&'o').copied().unwrap_or(0) - 1) * 6);

    let mut rearranged_dist = 0;
    let mut pos = 0;

    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        let count = freq_map.get(&c).copied().unwrap_or(0);
        if count == 0 {
            continue;
        }

        let next_idx = waypoint_index(c);
        rearranged_dist += step_distance(pos, next_idx) + (count - 1) * PATH_LEN;
        pos = next_idx;
    }

    println!("rearranged distance: {}", rearranged_dist);
}
