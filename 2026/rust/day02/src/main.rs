use std::{collections::HashMap, error::Error, fmt::Display, fs};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
enum Position {
    #[default]
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl Position {
    const COUNT: i32 = 6;

    fn distance_to(self, next: Self) -> usize {
        if self == next {
            return Self::COUNT as usize;
        }

        (next as i32 - self as i32).rem_euclid(Self::COUNT) as usize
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

impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Position::Red => 'r',
                Position::Orange => 'o',
                Position::Yellow => 'y',
                Position::Green => 'g',
                Position::Blue => 'b',
                Position::Violet => 'v',
            }
        )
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

fn main() -> Result<(), Box<dyn Error>> {
    let input = fs::read_to_string("input.txt")?;
    let line = input.lines().next().ok_or("empty input")?;
    let mut robot = Robot::default();

    for letter in line.chars() {
        let next_position = letter.try_into()?;
        robot.travel(next_position);
    }

    println!("Part 1 solution: {}", robot.distance_traveled);

    let mut robot = Robot::default();
    let mut letter_counts: HashMap<Position, usize> = HashMap::new();
    let mut new_program = String::new();
    let mut current_position = Position::Red;

    for letter in line.chars() {
        *letter_counts.entry(letter.try_into()?).or_insert(0) += 1;
    }

    while let Some(furthest_position) = letter_counts
        .keys()
        .copied()
        .max_by_key(|position| current_position.distance_to(*position))
    {
        let count = letter_counts.remove(&furthest_position).unwrap();
        new_program.push_str(&furthest_position.to_string().repeat(count));
        current_position = furthest_position;
    }

    for letter in new_program.chars() {
        let next_position = letter.try_into()?;
        robot.travel(next_position);
    }

    println!("Part 2 solution: {}", robot.distance_traveled);

    Ok(())
}
