fn check_line_against_pattern(line: &str, pattern: &str) -> bool {
    let line = line.chars().collect::<Vec<_>>();
    let mut pattern = pattern.chars().collect::<Vec<_>>();
    let size = pattern.len();
    for i in 0..line.len() {
        let l = line[i];
        let p = pattern[i % size];
        match (l, p) {
            ('?', '?') | ('?', _) => {}
            (_, '?') => {
                pattern[i % size] = l;
            }
            _ => {
                if l != p {
                    return false;
                }
            }
        }
    }
    println!(
        "  final pattern: {:?} [{}]",
        pattern.iter().collect::<String>(),
        size
    );
    true
}

fn main() -> Result<(), std::io::Error> {
    let mut lines = Vec::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        lines.push(line.to_owned());
    }

    // part 1
    {
        let mut instructions = 0;
        for line in lines.iter() {
            println!("line '{}'", line);
            let mut matched = false;
            for i in 1..line.len() {
                if check_line_against_pattern(line, &line[..i]) {
                    instructions += i;
                    matched = true;
                    break;
                }
            }
            if !matched {
                println!(" no matching sub-pattern found");
                instructions += line.len();
            }
        }
        println!("instructions: {}", instructions);
    }

    // part 2
    {
        let long_line = lines.concat();

        println!("line[{}]", long_line.len());
        let mut matched = false;
        for i in 1..long_line.len() {
            if check_line_against_pattern(&long_line, &long_line[..i]) {
                println!(" matched sub-pattern of length {}", i);
                matched = true;
                break;
            }
        }
        if !matched {
            println!(" no matching sub-pattern found => {}", long_line.len());
        }
    }

    Ok(())
}
