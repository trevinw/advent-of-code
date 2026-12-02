use std::{
    error::Error,
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(PartialEq, Eq)]
enum Position {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Position {
    pub fn distance_between(position1: &Position, position2: &Position) -> usize {
        match position1 {
            Position::Red => match position2 {
                Position::Red => 6,
                Position::Orange => 1,
                Position::Yellow => 2,
                Position::Green => 3,
                Position::Blue => 4,
                Position::Violet => 5,
            },
            Position::Orange => match position2 {
                Position::Red => 5,
                Position::Orange => 6,
                Position::Yellow => 1,
                Position::Green => 2,
                Position::Blue => 3,
                Position::Violet => 4,
            },
            Position::Yellow => match position2 {
                Position::Red => 4,
                Position::Orange => 5,
                Position::Yellow => 6,
                Position::Green => 1,
                Position::Blue => 2,
                Position::Violet => 3,
            },
            Position::Green => match position2 {
                Position::Red => 3,
                Position::Orange => 4,
                Position::Yellow => 5,
                Position::Green => 6,
                Position::Blue => 1,
                Position::Violet => 2,
            },
            Position::Blue => match position2 {
                Position::Red => 2,
                Position::Orange => 3,
                Position::Yellow => 4,
                Position::Green => 5,
                Position::Blue => 6,
                Position::Violet => 1,
            },
            Position::Violet => match position2 {
                Position::Red => 1,
                Position::Orange => 2,
                Position::Yellow => 3,
                Position::Green => 4,
                Position::Blue => 5,
                Position::Violet => 6,
            },
        }
    }
}

impl TryFrom<char> for Position {
    type Error = &'static str;

    fn try_from(letter: char) -> Result<Self, Self::Error> {
        match letter {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err("invalid character"),
        }
    }
}

struct Robot {
    pub distance_traveled: usize,
    current_position: Position,
}

impl Robot {
    pub fn travel(&mut self, next_position: Position) {
        self.distance_traveled +=
            Position::distance_between(&self.current_position, &next_position);
        self.current_position = next_position;
    }
}

impl Default for Robot {
    fn default() -> Self {
        Self {
            distance_traveled: 0,
            current_position: Position::Red,
        }
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let line = reader.lines().next().unwrap()?;
    let mut robot = Robot::default();

    for letter in line.chars() {
        let next_position: Position = letter.try_into()?;
        robot.travel(next_position);
    }

    println!("{}", robot.distance_traveled);

    Ok(())
}
