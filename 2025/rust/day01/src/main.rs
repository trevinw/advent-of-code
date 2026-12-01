use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

enum Direction {
    Left,
    Right,
}

struct Safe {
    position: u8,
    pub times_at_zero: usize,
}

impl Safe {
    fn rotate_left(&mut self, mut distance: usize) {
        while distance > 0 {
            if self.position == 0 {
                self.position = 99;
            } else {
                self.position -= 1;
            }

            distance -= 1;
        }

        if self.position == 0 {
            self.times_at_zero += 1;
        }
    }

    fn rotate_right(&mut self, mut distance: usize) {
        while distance > 0 {
            if self.position == 99 {
                self.position = 0;
            } else {
                self.position += 1;
            }

            distance -= 1;
        }

        if self.position == 0 {
            self.times_at_zero += 1;
        }
    }

    pub fn rotate(&mut self, direction: Direction, distance: usize) {
        match direction {
            Direction::Left => self.rotate_left(distance),
            Direction::Right => self.rotate_right(distance),
        }
    }
}

impl Default for Safe {
    fn default() -> Self {
        Self {
            position: 50,
            times_at_zero: 0,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let mut safe = Safe::default();

    for line in reader.lines() {
        let line = line?;
        let mut chars = line.chars();
        let direction = match chars.next().unwrap() {
            'L' => Direction::Left,
            'R' => Direction::Right,
            _ => panic!("Invalid input"),
        };
        let distance: usize = chars.collect::<String>().parse()?;

        safe.rotate(direction, distance);
    }

    println!("{}", safe.times_at_zero);

    Ok(())
}
