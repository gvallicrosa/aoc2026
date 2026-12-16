use regex::Regex;
use std::collections::{HashMap, HashSet, VecDeque};
#[derive(Debug, PartialEq, Eq, Hash)]
enum Operations {
    Nothing,
    Append { value: i64 },             // [A]
    Multiply { value: i64 },           // [*A]
    Divide { value: i64 },             // [/A]
    Substitute { from: i64, to: i64 }, // [A->B]
    Octal,                             // [oct]
    BackSpace,                         // [bksp]
}

impl Operations {
    fn from(line: &str) -> Self {
        let re_append = Regex::new(r"^\[(\d+)\]$").unwrap();
        let re_multiply = Regex::new(r"^\[\*(\d+)\]$").unwrap();
        let re_divide = Regex::new(r"^\[/(\d+)\]$").unwrap();
        let re_substitute = Regex::new(r"^\[(\d+)->(\d+)\]$").unwrap();
        if let Some(caps) = re_append.captures(line) {
            let value = caps[1].parse::<i64>().unwrap();
            return Self::Append { value };
        }
        if let Some(caps) = re_multiply.captures(line) {
            let value = caps[1].parse::<i64>().unwrap();
            return Self::Multiply { value };
        }
        if let Some(caps) = re_divide.captures(line) {
            let value = caps[1].parse::<i64>().unwrap();
            return Self::Divide { value };
        }
        if let Some(caps) = re_substitute.captures(line) {
            let from = caps[1].parse::<i64>().unwrap();
            let to = caps[2].parse::<i64>().unwrap();
            return Self::Substitute { from, to };
        }
        if line == "[oct]" {
            return Self::Octal;
        }
        if line == "[bksp]" {
            return Self::BackSpace;
        }
        unimplemented!()
    }

    fn apply(&self, value: i64) -> i64 {
        match self {
            Self::Nothing => value,
            Self::Append { value: v } => value * 10 + v,
            Self::Multiply { value: v } => value * v,
            Self::Divide { value: v } => value / v,
            Self::Substitute { from, to } => {
                let s = value.to_string();
                let s = s.replace(&from.to_string(), &to.to_string());
                s.parse::<i64>().unwrap()
            }
            Self::Octal => {
                let s = format!("{:o}", value);
                s.parse::<i64>().unwrap()
            }
            Self::BackSpace => value / 10,
        }
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut operations = Vec::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let mut parts = line.split_whitespace();
        while let Some(part) = parts.next() {
            operations.push(Operations::from(part));
        }
    }
    operations.push(Operations::Nothing);
    dbg!(&operations);

    // part 1
    {
        let mut values = HashMap::new();

        for op0 in operations.iter() {
            for op1 in operations.iter() {
                for op2 in operations.iter() {
                    let v = op2.apply(op1.apply(op0.apply(0)));
                    if v != 0 {
                        let _ = *values.entry(v).or_insert((op0, op1, op2));
                    }
                }
            }
        }
        let mut unique_values: Vec<_> = values.keys().collect();
        unique_values.sort();
        let mut sum = 0;
        for v in &unique_values {
            println!("{}: {:?}", v, values.get(v).unwrap());
            sum += *v;
        }
        dbg!(sum);
    }

    // part 2
    {
        let mut explored = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(0);
        while let Some(value) = queue.pop_front() {
            for op in &operations {
                let new_value = op.apply(value);
                // max 4 digits rule
                if new_value.abs() > 9999 {
                    continue;
                }
                // not explored yet
                if !explored.contains(&new_value) {
                    queue.push_back(new_value);
                }
            }
            explored.insert(value);
        }
        let mut sum = 0;
        for v in &explored {
            sum += *v;
        }
        dbg!(sum);
    }

    Ok(())
}
