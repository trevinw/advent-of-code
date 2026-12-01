use std::{
    collections::HashMap,
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let mut map: HashMap<usize, usize> = HashMap::new();

    for line in reader.lines() {
        let id: usize = line?.parse()?;

        *map.entry(id).or_default() += 1;
    }

    let mut sorted: Vec<_> = map.into_iter().collect();
    sorted.sort_unstable_by_key(|&(_id, count)| count);

    let part1_output: usize = sorted
        .iter()
        .rev()
        .take(3)
        .map(|&(id, _count)| id)
        .product();
    let part2_output: usize = sorted.iter().take(3).map(|&(id, _count)| id).product();
    println!("Part 1 output: {part1_output}");
    println!("Part 2 output: {part2_output}");

    Ok(())
}
