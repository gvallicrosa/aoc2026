use regex::Regex;
use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug, PartialEq, Eq, Hash)]
enum Condition {
    IsAt { x: i64, y: i64 },
    IsFrom { dx: i64, dy: i64, from: String },
    IsBetween { start: String, end: String },
}

impl Condition {
    fn from(line: &str) -> (String, Self) {
        let re_is_at = Regex::new(r"^(\w+) is at (\d+),(\d+)$").unwrap();
        let re_is_from = Regex::new(r"^(\w+) is ([+-]\d+),([+-]\d+) from (\w+)$").unwrap();
        let re_is_between = Regex::new(r"^(\w+) is between (\w+) and (\w+)$").unwrap();

        if let Some(caps) = re_is_at.captures(line) {
            let src = caps[1].to_string();
            let x = caps[2].parse::<i64>().unwrap();
            let y = caps[3].parse::<i64>().unwrap();
            return (src, Self::IsAt { x, y });
        }
        if let Some(caps) = re_is_from.captures(line) {
            let src = caps[1].to_string();
            let dx = caps[2].parse::<i64>().unwrap();
            let dy = caps[3].parse::<i64>().unwrap();
            let from = caps[4].to_string();
            return (src, Self::IsFrom { dx, dy, from });
        }
        if let Some(caps) = re_is_between.captures(line) {
            let src = caps[1].to_string();
            let start = caps[2].to_string();
            let end = caps[3].to_string();
            return (src, Self::IsBetween { start, end });
        }
        unimplemented!()
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut conditions = HashMap::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        // dbg!(line);
        let (src, cond) = Condition::from(line);
        // dbg!(&cond);
        conditions.insert(src, cond);
    }

    // part 1
    {
        let mut coordinates = HashMap::new();
        let mut queue = VecDeque::new();
        queue.push_back("SHOVEL".to_string());

        while queue.len() > 0 {
            let src = queue.front().unwrap().clone();
            dbg!(&src);
            let cond = conditions.get(&src).unwrap();
            match cond {
                Condition::IsAt { x, y } => {
                    coordinates.insert(src.clone(), (*x, *y));
                    queue.pop_front();
                }
                Condition::IsFrom { dx, dy, from } => {
                    if let Some(&(fx, fy)) = coordinates.get(from) {
                        coordinates.insert(src.clone(), (fx + dx, fy + dy));
                        queue.pop_front();
                    } else {
                        queue.push_front(from.clone());
                    }
                }
                Condition::IsBetween { start, end } => {
                    if let (Some(&(sx, sy)), Some(&(ex, ey))) =
                        (coordinates.get(start), coordinates.get(end))
                    {
                        coordinates.insert(src.clone(), ((sx + ex) / 2, (sy + ey) / 2));
                        queue.pop_front();
                    } else {
                        if !coordinates.contains_key(start) {
                            queue.push_front(start.clone());
                        }
                        if !coordinates.contains_key(end) {
                            queue.push_front(end.clone());
                        }
                    }
                }
            }
        }
        dbg!(&coordinates[&"SHOVEL".to_string()]);
    }

    Ok(())
}
