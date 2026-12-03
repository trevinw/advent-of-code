use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let mut squares: usize = 0;
    let input = fs::read_to_string("input.txt")?;
    let lines: Vec<&str> = input.lines().collect();
    for (row_index, row) in lines.iter().enumerate() {
        let tree_indices: Vec<usize> = row
            .char_indices()
            .filter_map(|(index, char)| (char == '#').then_some(index))
            .collect();

        for &left_index in &tree_indices {
            for &right_index in &tree_indices {
                if left_index >= right_index {
                    continue;
                }

                let distance_between = right_index - left_index;
                let bottom_row_index = row_index + distance_between;

                if bottom_row_index >= lines.len() {
                    continue;
                }

                if lines[bottom_row_index].chars().nth(left_index).unwrap() == '#'
                    && lines[bottom_row_index].chars().nth(right_index).unwrap() == '#'
                {
                    squares += 1;
                }
            }
        }
    }

    println!("{}", squares);

    Ok(())
}
