use std::io::Error;

#[derive(Clone, Copy)]
enum Direction {
    NORTH,
    EAST,
    SOUTH,
    WEST,
}

#[derive(Debug)]
enum Turn {
    LEFT,
    RIGHT,
}

struct Person {
    position: (i32, i32),
    direction: Direction,
}

impl Person {
    fn new(position: (i32, i32), direction: Direction) -> Self {
        Person {
            position,
            direction,
        }
    }

    fn turn(&mut self, turn: Turn) {
        self.direction = self.direction.rotate(turn);
    }

    fn move_forward(&mut self, steps: i32) {
        let movement = self.direction.to_vector();
        self.position.0 += movement.0 * steps;
        self.position.1 += movement.1 * steps;
    }
}

impl Direction {
    fn rotate(self, turn: Turn) -> Direction {
        match (self, turn) {
            (Direction::NORTH, Turn::LEFT) => Direction::WEST,
            (Direction::NORTH, Turn::RIGHT) => Direction::EAST,
            (Direction::EAST, Turn::LEFT) => Direction::NORTH,
            (Direction::EAST, Turn::RIGHT) => Direction::SOUTH,
            (Direction::SOUTH, Turn::LEFT) => Direction::EAST,
            (Direction::SOUTH, Turn::RIGHT) => Direction::WEST,
            (Direction::WEST, Turn::LEFT) => Direction::SOUTH,
            (Direction::WEST, Turn::RIGHT) => Direction::NORTH,
        }
    }

    fn to_vector(&self) -> (i32, i32) {
        // Convert the current direction to a vector representation. &self is a reference to the current direction
        match self {
            Direction::NORTH => (0, 1),
            Direction::EAST => (1, 0),
            Direction::SOUTH => (0, -1),
            Direction::WEST => (-1, 0),
        }
    }

    fn current_direction(&self) -> &str {
        // Return the current direction as a string. &self is a reference to the current direction
        match self {
            Direction::NORTH => "NORTH",
            Direction::EAST => "EAST",
            Direction::SOUTH => "SOUTH",
            Direction::WEST => "WEST",
        }
    }
}

fn main() {
    // Read instructions from the CSV file
    let instructions =
        read_instructions_from_csv("movement_instr.csv").expect("Failed to read instructions");

    // Create a person with an initial position and direction
    let mut person = Person::new((0, 0), Direction::NORTH);
    println!(
        "Starting position: ({x},{y}), facing {z}",
        x = person.position.0,
        y = person.position.1,
        z = person.direction.current_direction(),
    );
    for (turn, steps) in instructions {
        person.turn(turn);
        person.move_forward(steps);
    }
    println!(
        "Final position: ({x},{y}), facing {z}",
        x = person.position.0,
        y = person.position.1,
        z = person.direction.current_direction(),
    );

    // Final distance from the starting point
    let distance = person.position.0.abs() + person.position.1.abs();
    println!("Distance from starting point: {distance}");
}

fn read_instructions_from_csv(file_path: &str) -> Result<Vec<(Turn, i32)>, Error> {
    let contents = std::fs::read_to_string(file_path).unwrap();

    let instructions: Vec<(Turn, i32)> = contents
        .trim() // Remove any leading/trailing whitespace from the entire content
        .split(",") // Split the content by commas to get individual instructions
        .map(|entry| {
            // Process each instruction entry, trimming whitespace and parsing the turn and steps
            let entry = entry.trim();
            let turn = if entry.starts_with("L") {
                Turn::LEFT
            } else if entry.starts_with("R") {
                Turn::RIGHT
            } else {
                panic!("Invalid turn instruction: {}", entry);
            };
            let steps: i32 = entry[1..].trim().parse().expect("Invalid step count");
            (turn, steps)
        })
        .collect(); // Collect the parsed instructions into a vector

    Ok(instructions)
}
