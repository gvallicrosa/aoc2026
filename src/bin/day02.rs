use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn compute_increment(from: &char, to: &char) ->  usize {
    if from == to {
        let increment = WAYPOINTS.len();
        // println!("  matched {} distance {}", c, increment);
        increment
    } else {
        let index = WAYPOINTS.iter().position(|&x| x == *from).unwrap();
        let new_index = WAYPOINTS.iter().position(|&x| x == *to).unwrap();
        let increment = (new_index + WAYPOINTS.len() - index) % WAYPOINTS.len();
        // println!("  moving {} distance {}", c, increment);
        increment
    }
}

fn prev_value(current: &char) -> char {
    let index = WAYPOINTS.iter().position(|&x| x == *current).unwrap();
    WAYPOINTS[(index + WAYPOINTS.len() - 1) % WAYPOINTS.len()]
}

fn total_count(counts: &HashMap<char, usize>) -> usize {
    WAYPOINTS.iter().map(|c| counts.get(c).unwrap_or(&0)).sum()
}

fn main() -> Result<(), std::io::Error> {
    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let program = line.trim();
        println!("program: {}", program);

        // part one
        {
            let mut current = WAYPOINTS[0];
            let mut distance = 0;
            for c in program.chars() {
                // println!("from {} to {}", WAYPOINTS[index], c);
                let increment = compute_increment(&current, &c);
                distance += increment;
                current = c;
            }
            dbg!(distance);
        }

        // part two
        {
            let mut counts = HashMap::new();
            for c in program.chars() {
                *counts.entry(c).or_insert(0) += 1;
            }
            // dbg!(&counts);

            let mut big_distance = 0;
            let mut current = WAYPOINTS[0];
            while total_count(&counts) != 0 {
                let val = *counts.get(&current).unwrap_or(&0);
                if val > 0 {
                    big_distance += val * compute_increment(&current, &current);
                    *counts.get_mut(&current).unwrap() = 0;
                } else {
                    // look for new current
                    let mut new_current = prev_value(&current);
                    while *counts.get(&new_current).unwrap_or(&0) == 0 {
                        new_current = prev_value(&new_current);
                    }
                    big_distance += compute_increment(&current, &new_current);
                    current = new_current;
                    *counts.get_mut(&current).unwrap() -= 1;
                }
            }
            dbg!(big_distance);
        }
    }

    Ok(())
}
