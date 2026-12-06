#[derive(Debug, Clone, PartialEq, Eq)]
enum Type {
    Tree,
    Ground,
}

fn main() -> Result<(), std::io::Error> {
    let mut map = Vec::new();
    // for line in include_str!("../input_example.txt")
        for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        map.push(
            line.trim()
                .chars()
                .map(|v| match v {
                    '#' => Type::Tree,
                    '.' => Type::Ground,
                    _ => panic!("Unexpected character"),
                })
                .collect::<Vec<Type>>(),
        );
    }

    // part 1: find how many squares of trees
    {
        let mut squares = 0;
        let mut squares_rotated = 0;
        for r in 0..map.len() {
            for c in 0..map[r].len() {
                if map[r][c] == Type::Tree {
                    // println!("tree {} {}", r, c);
                    for d in 1..map.len() + 10 {
                        let mut ok = true;
                        if r + d >= map.len() {
                            ok = false;
                        }
                        if c + d >= map[r].len() {
                            ok = false;
                        }
                        if ok {
                            if map[r + d][c] == Type::Tree
                                && map[r][c + d] == Type::Tree
                                && map[r + d][c + d] == Type::Tree
                            {
                                // let square = Square {
                                //     top_left: Point { x: c, y: r },
                                //     bottom_right: Point { x: c + d, y: r + d },
                                // };
                                squares += 1;
                                squares_rotated += 1;
                            }
                        }

                        // part 2: rotated squares, split size into two movements
                        for dr in 1..d {
                            let dc = d - dr;
                            // println!("  dr: {}, dc: {}", dr, dc);
                            // positions are
                            // (r, c) -> top-left
                            // (r - dr,      c + dc)
                            if r < dr {
                                continue;
                            }
                            if c + dc >= map[r].len() {
                                continue;
                            }
                            // (r - dr + dc, c + dc + dr) -> opposite corner
                            if r + dc < dr {
                                continue;
                            }
                            if r + dc - dr >= map.len() {
                                continue;
                            }
                            if c + dc + dr >= map[r].len() {
                                continue;
                            }
                            // (r      + dc, c      + dr)
                            if r + dc >= map.len() {
                                continue;
                            }
                            if c + dr >= map[r].len() {
                                continue;
                            }

                            if map[r - dr][c + dc] == Type::Tree
                                && map[r + dc - dr][c + dc + dr] == Type::Tree
                                && map[r + dc][c + dr] == Type::Tree
                            {
                                // println!("    square");
                                squares_rotated += 1;
                            }
                        }
                    }
                }
            }
        }
        dbg!(squares);
        dbg!(squares_rotated);
    }

    Ok(())
}
