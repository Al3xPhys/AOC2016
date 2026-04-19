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

struct Point {
    x: i32,
    y: i32,
}

struct Segment {
    start: Point,
    end: Point,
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

    let mut old_segs = Vec::new(); // Vector to store previous segments
    for (turn, steps) in instructions {
        let old_postion = person.position; // Store the current position before moving

        // Update the person's direction and position based on the turn and steps
        person.turn(turn);
        person.move_forward(steps);

        let new_position = person.position; // Store the new position after moving

        // Create a new segment from the old position to the new position]
        let new_seg = Segment {
            start: Point {
                x: old_postion.0,
                y: old_postion.1,
            },
            end: Point {
                x: new_position.0,
                y: new_position.1,
            },
        };

        // Check for intersections with previous segments
        if let Some(intersection) = check_intersections(&new_seg, &old_segs) {
            let distance = intersection.x.abs() + intersection.y.abs();
            println!(
                "Intersection found at: ({x},{y}) with distance {d} from starting point",
                x = intersection.x,
                y = intersection.y,
                d = distance
            );
            break; // Stop processing further instructions if an intersection is found
        }

        old_segs.push(new_seg); // Add the new segment to the list of old segments

        println!(
            "Moved to: ({x},{y}), facing {z}",
            x = person.position.0,
            y = person.position.1,
            z = person.direction.current_direction(),
        );
    }

    // distance from the starting point to the first intersection (or final position if no intersection)
    let distance = person.position.0.abs() + person.position.1.abs();
    println!("Distance from starting point: {distance}");
}

fn check_intersections(new_seg: &Segment, old_segs: &[Segment]) -> Option<Point> {
    for old_seg in old_segs {
        if let Some(intersection) = intersects(new_seg, old_seg) {
            // The new segment always starts where the previous segment ended.
            // Ignore that shared endpoint so turns are not treated as revisits.
            if intersection.x == new_seg.start.x && intersection.y == new_seg.start.y {
                continue;
            }
            return Some(intersection);
        }
    }
    None
}

fn intersects(seg1: &Segment, seg2: &Segment) -> Option<Point> {
    let a_vertical = seg1.start.x == seg1.end.x;
    let b_vertical = seg2.start.x == seg2.end.x;

    if a_vertical && !b_vertical {
        let x = seg1.start.x;
        let y = seg2.start.y;

        if in_range(x, seg2.start.x, seg2.end.x) && in_range(y, seg1.start.y, seg1.end.y) {
            return Some(Point { x, y });
        }
    } else if !a_vertical && b_vertical {
        let x = seg2.start.x;
        let y = seg1.start.y;

        if in_range(x, seg1.start.x, seg1.end.x) && in_range(y, seg2.start.y, seg2.end.y) {
            return Some(Point { x, y });
        }
    }
    None
}

fn in_range(val: i32, start: i32, end: i32) -> bool {
    let min = start.min(end);
    let max = start.max(end);
    val >= min && val <= max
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
