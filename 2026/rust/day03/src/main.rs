use std::{error::Error, fs};

fn count_squares(input: &str) -> usize {
    let rows: Vec<_> = input.lines().map(str::as_bytes).collect();
    let mut squares = 0;

    for (row_index, row) in rows.iter().enumerate() {
        let tree_indices: Vec<_> = row
            .iter()
            .enumerate()
            .filter_map(|(index, &cell)| (cell == b'#').then_some(index))
            .collect();

        for (i, &left) in tree_indices.iter().enumerate() {
            for &right in &tree_indices[i + 1..] {
                let side_length = right - left;

                let Some(bottom_row) = rows.get(row_index + side_length) else {
                    break;
                };

                if bottom_row[left] == b'#' && bottom_row[right] == b'#' {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;
    let part1 = count_squares(&input);

    println!("Part 1: {part1}");

    Ok(())
}
