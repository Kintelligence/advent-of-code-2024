use std::{cmp, fmt};

use crate::points::directions::Direction::{self};

pub const CONNECTIONS: [Connection; 6] = [
    Connection::NorthEast,
    Connection::NorthSouth,
    Connection::NorthWest,
    Connection::EastSouth,
    Connection::EastWest,
    Connection::SouthWest,
];

#[derive(PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Connection {
    NorthEast = 0,
    NorthSouth = 1,
    NorthWest = 2,
    EastSouth = 3,
    EastWest = 4,
    SouthWest = 5,
}

impl Connection {
    pub fn from(a: Direction, b: Direction) -> Option<Connection> {
        let (from, to) = match a.cmp(&b) {
            cmp::Ordering::Less => (a, b),
            cmp::Ordering::Equal => return None,
            cmp::Ordering::Greater => (b, a),
        };

        match (from, to) {
            (Direction::North, Direction::East) => Some(Connection::NorthEast),
            (Direction::North, Direction::South) => Some(Connection::NorthSouth),
            (Direction::North, Direction::West) => Some(Connection::NorthWest),
            (Direction::East, Direction::West) => Some(Connection::EastWest),
            (Direction::East, Direction::South) => Some(Connection::EastSouth),
            (Direction::South, Direction::West) => Some(Connection::SouthWest),
            _ => None,
        }
    }

    pub fn go(&self, direction: Direction) -> Option<Direction> {
        let (from, to) = self.directions();
        if direction == from {
            return Some(to);
        }
        if direction == to {
            return Some(from);
        }

        Option::None
    }

    pub fn directions(&self) -> (Direction, Direction) {
        match self {
            Connection::NorthSouth => (Direction::North, Direction::South),
            Connection::EastWest => (Direction::East, Direction::West),
            Connection::NorthEast => (Direction::North, Direction::East),
            Connection::EastSouth => (Direction::East, Direction::South),
            Connection::SouthWest => (Direction::South, Direction::West),
            Connection::NorthWest => (Direction::West, Direction::North),
        }
    }

    pub fn contains(&self, direction: Direction) -> bool {
        match (self, direction) {
            (Connection::NorthEast, Direction::North) => true,
            (Connection::NorthEast, Direction::East) => true,
            (Connection::NorthSouth, Direction::North) => true,
            (Connection::NorthSouth, Direction::South) => true,
            (Connection::NorthWest, Direction::North) => true,
            (Connection::NorthWest, Direction::West) => true,
            (Connection::EastSouth, Direction::East) => true,
            (Connection::EastSouth, Direction::South) => true,
            (Connection::EastWest, Direction::East) => true,
            (Connection::EastWest, Direction::West) => true,
            (Connection::SouthWest, Direction::South) => true,
            (Connection::SouthWest, Direction::West) => true,
            (_, _) => false,
        }
    }

    pub fn is_to(&self, direction: Direction) -> bool {
        match (self, direction) {
            (Connection::NorthEast, Direction::East) => true,
            (Connection::NorthSouth, Direction::South) => true,
            (Connection::NorthWest, Direction::West) => true,
            (Connection::EastSouth, Direction::South) => true,
            (Connection::EastWest, Direction::West) => true,
            (Connection::SouthWest, Direction::West) => true,
            (_, _) => false,
        }
    }

    pub fn is_from(&self, direction: Direction) -> bool {
        match (self, direction) {
            (Connection::NorthEast, Direction::North) => true,
            (Connection::NorthSouth, Direction::North) => true,
            (Connection::NorthWest, Direction::North) => true,
            (Connection::EastSouth, Direction::East) => true,
            (Connection::EastWest, Direction::East) => true,
            (Connection::SouthWest, Direction::South) => true,
            (_, _) => false,
        }
    }
}

impl std::fmt::Display for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Connection::NorthSouth => "│",
                Connection::EastWest => "─",
                Connection::NorthEast => "└",
                Connection::EastSouth => "┌",
                Connection::SouthWest => "┐",
                Connection::NorthWest => "┘",
            }
        )
    }
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Connection::NorthSouth => "│",
                Connection::EastWest => "─",
                Connection::NorthEast => "└",
                Connection::EastSouth => "┌",
                Connection::SouthWest => "┐",
                Connection::NorthWest => "┘",
            }
        )
    }
}
