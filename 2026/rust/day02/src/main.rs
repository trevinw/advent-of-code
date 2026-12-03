use std::{error::Error, fs};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Position {
    #[default]
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Position {
    const COUNT: usize = 6;

    fn distance_to(self, next: Self) -> usize {
        if self == next {
            return Self::COUNT;
        }

        (next as usize + Self::COUNT - self as usize) % Self::COUNT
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
            _ => Err("invalid position character"),
        }
    }
}

#[derive(Debug, Default)]
struct Robot {
    distance_traveled: usize,
    current_position: Position,
}

impl Robot {
    fn travel(&mut self, next_position: Position) {
        self.distance_traveled += self.current_position.distance_to(next_position);

        self.current_position = next_position;
    }
}

fn solve(program: &str) -> Result<(usize, usize), &'static str> {
    let mut robot = Robot::default();
    let mut instruction_count = 0;
    let mut max_loss = 0;

    for letter in program.chars() {
        let position = Position::try_from(letter)?;

        // Part 1
        robot.travel(position);

        // Part 2
        instruction_count += 1;

        let loss = Position::COUNT - Position::Red.distance_to(position);
        max_loss = max_loss.max(loss);
    }

    let part1 = robot.distance_traveled;
    let part2 = instruction_count * Position::COUNT - max_loss;

    Ok((part1, part2))
}

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;
    let program = input.lines().next().ok_or("empty input")?;

    let (part1, part2) = solve(program)?;

    println!("Part 1: {part1}");
    println!("Part 2: {part2}");

    Ok(())
}
