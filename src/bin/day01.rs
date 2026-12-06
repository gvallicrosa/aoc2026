use std::collections::HashMap;

fn main() -> Result<(), std::io::Error> {
    let mut counts = HashMap::new();

    // for line in include_str!("../input_example.txt")
    for line in include_str!("../input.txt")
        .replace("\r\n", "\n")
        .split("\n")
    {
        let value = line.parse::<usize>().unwrap();
        *counts.entry(value).or_insert(0) += 1;
    }

    // solve 1
    // find three biggest counts labels
    let mut counts_vec: Vec<_> = counts.iter().collect();
    counts_vec.sort_by(|a, b| b.1.cmp(a.1));
    let top_three: Vec<_> = counts_vec.iter().take(3).collect();
    let product = top_three.iter().fold(1, |acc, &&(name, _count)| acc * name);
    dbg!(product);

    // solve 2
    // find three smallest counts labels
    let mut counts_vec: Vec<_> = counts.iter().collect();
    counts_vec.sort_by(|a, b| a.1.cmp(b.1));
    let bottom_three: Vec<_> = counts_vec.iter().take(3).collect();
    let product_bottom = bottom_three
        .iter()
        .fold(1, |acc, &&(name, _count)| acc * name);
    dbg!(product_bottom);

    Ok(())
}
