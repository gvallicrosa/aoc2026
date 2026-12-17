struct Password {
    seed: String,
    start: usize,
    length: usize,
}

impl Password {
    fn generate(&self) -> String {
        let mut chars: Vec<_> = self.seed.chars().collect();
        let min_len = self.start + self.length;
        let mut index = 1;
        while chars.len() < min_len {
            let vec_index = index - 1;
            for i in (0..index).rev() {
                chars.push(chars[vec_index + i]);
            }

            // next loop
            index += 1;
        }

        // password
        chars[self.start - 1..self.start - 1 + self.length]
            .iter()
            .collect::<String>()
    }

    fn generate_big(&self) -> String {
        let start = self.start + 100_000_000_000_000;
        let chars: Vec<_> = self.seed.chars().collect();
        let size = chars.len();
        let mut solution = Vec::new();

        for i in 0..self.length {
            let mut v = start + i;
            // look for letter of the initial char set
            while v > size {
                let (set, pos) = find_set(v - size);
                v = set + (set - pos);
            }
            solution.push(chars[v - 1]); // actual index is -1
        }

        solution.iter().collect::<String>()
    }
}

fn triangular(n: usize) -> usize {
    n * (n + 1) / 2
}

/// Find set and position within set of a number `n`. Returns `(k, position_in_set)`.
///
/// 1
/// 2, 3
/// 4, 5, 6
/// 7, 8, 9, 10
///
/// Example:
///   n = 1 => set = 1, position_in_set = 1
///   n = 2 => set = 2, position_in_set = 1
///   n = 5 => set = 3, position_in_set = 2
///   n = 9 => set = 4, position_in_set = 3
fn find_set(n: usize) -> (usize, usize) {
    let mut low = 1;
    let mut high = 1;

    while triangular(high) < n {
        high *= 2;
    }

    while low < high {
        let mid = low + (high - low) / 2;
        if triangular(mid) >= n {
            high = mid;
        } else {
            low = mid + 1;
        }
    }

    let set = low;
    let previous = triangular(set - 1);
    let position_in_set = n - previous;

    (set, position_in_set)
}

fn main() -> Result<(), std::io::Error> {
    let mut seed = None;
    let mut start = None;
    let mut length = None;
    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        if line.starts_with("Seed:") {
            seed = Some(line.split_whitespace().nth(1).unwrap().to_string());
        } else if line.starts_with("Password start:") {
            start = Some(
                line.split_whitespace()
                    .nth(2)
                    .unwrap()
                    .parse::<usize>()
                    .unwrap(),
            );
        } else if line.starts_with("Password length:") {
            length = Some(
                line.split_whitespace()
                    .nth(2)
                    .unwrap()
                    .parse::<usize>()
                    .unwrap(),
            );
        }
    }
    let pass = Password {
        seed: seed.unwrap(),
        start: start.unwrap(),
        length: length.unwrap(),
    };

    // part 1
    {
        dbg!(pass.generate());
    }

    // part 2
    {
        dbg!(pass.generate_big());
    }

    Ok(())
}
