use std::collections::HashMap;

fn main() {
    const PUZZLE_INPUT: &str = include_str!("../input/puzzle1.txt");
    let travel_distance: usize = total_distance(PUZZLE_INPUT);
    let maximum_distance: usize = maximize_route(PUZZLE_INPUT);
    println!("Total distance travelled by robot: {}", travel_distance);
    println!("The largest amount of steps rearranging current program: {}", maximum_distance);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum WayPoints {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

impl WayPoints {
    fn from_char(c: char) -> Option<Self> {
        match c {
            'r' => Some(WayPoints::Red),
            'o' => Some(WayPoints::Orange),
            'y' => Some(WayPoints::Yellow),
            'g' => Some(WayPoints::Green),
            'b' => Some(WayPoints::Blue),
            'v' => Some(WayPoints::Violet),
            _ => None,
        }
    }

    fn distance_to(self, next: WayPoints) -> usize {
        let a = self as usize;
        let b = next as usize;
        let max_travel = 6;

        if a < b {
            b - a 
        } else if a > b {
            (max_travel - a) + b
        } else {
            max_travel
        }
    }

    fn from_index(index: usize) -> Self {
        match index % 6 {
            0 => Self::Red,
            1 => Self::Orange,
            2 => Self::Yellow,
            3 => Self::Green,
            4 => Self::Blue,
            _ => Self::Violet,
        }
    }
}

fn total_distance(program: &str) -> usize {
    let mut current = WayPoints::Red;
    let mut total = 0;

    for c in program.chars() {
        if let Some(next) = WayPoints::from_char(c) {
            total += current.distance_to(next);
            current = next;
        }
    }

    total
}

fn maximize_route(program: &str) -> usize {
    let mut route_points: HashMap<WayPoints, usize> = HashMap::new();
    let mut total_steps = 0;

    for c in program.chars() {
        if let Some(wp) = WayPoints::from_char(c) {
            *route_points.entry(wp).or_insert(0) += 1;
            total_steps += 1;
        }
    }

    let mut current = WayPoints::Red;
    let mut total_distance: usize = 0;

    for _ in 0..total_steps {
        let current_index = current as usize;

        for back_steps in 0..6 {
            let candidate_index = (current_index + 6 - back_steps) % 6;
            let candidate = WayPoints::from_index(candidate_index);

            if let Some(count) = route_points.get_mut(&candidate) {
                if *count > 0 {
                    *count -= 1;
                    total_distance += current.distance_to(candidate);
                    current = candidate;
                    break;
                }
            }
        }
    }

    total_distance
}

