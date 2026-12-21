use std::hash::Hash;

use crate::{
    grid::{
        Grid,
        edges::Orientation::{Horizontal, Vertical},
    },
    points::{
        directions::Direction::{self, East, North, South, West},
        point::Point,
    },
};

pub struct EdgeGrid<T> {
    width: usize,
    height: usize,
    edges: Vec<T>,
}

impl<T: Clone> EdgeGrid<T> {
    pub fn from<TGrid>(grid: &Grid<TGrid>, filled_with: T) -> Self {
        let height = grid.height;
        let width = grid.width;
        EdgeGrid {
            height,
            width,
            edges: vec![filled_with; (width + 1) * height + (height + 1) * width],
        }
    }

    pub fn fill(&mut self, fill: T) {
        self.edges.fill(fill);
    }
}

impl<T> EdgeGrid<T> {
    pub fn same_size_with<TNew>(&self, fill: TNew) -> EdgeGrid<TNew>
    where
        TNew: Clone,
    {
        EdgeGrid {
            width: self.width,
            height: self.height,
            edges: vec![fill; (self.width + 1) * self.height + (self.height + 1) * self.width],
        }
    }

    pub fn get_index(&self, x: usize, y: usize, direction: Direction) -> usize {
        match direction {
            Direction::North => (self.width + 1) * self.height + y * (self.width) + x,
            Direction::East => y * (self.width + 1) + x + 1,
            Direction::South => (self.width + 1) * self.height + (y + 1) * (self.width) + x,
            Direction::West => y * (self.width + 1) + x,
            _ => panic!("unsuported direction"),
        }
    }

    pub fn edges(&self) -> Edges {
        Edges {
            orientation: Horizontal,
            height: self.height,
            width: self.width,
            x: 0,
            y: 0,
        }
    }

    pub fn outer_edges(&self) -> OuterEdges {
        OuterEdges {
            direction: North,
            height: self.height,
            width: self.width,
            i: 0,
        }
    }
}

impl<T> EdgeGrid<T>
where
    T: std::fmt::Debug,
{
    pub fn print_debug(&self, unit_width: usize) -> String {
        let mut str = String::new();

        for y in 0..self.height {
            str.push_str("     ");
            for x in 0..self.width {
                str.push_str(&format!(
                    "{:width$?} ",
                    &self[(x, y, North)],
                    width = unit_width,
                ));
            }
            str.push('\n');

            str.push_str(&format!("{:3} ", y % 1000));
            for x in 0..=self.width {
                str.push_str(&format!(
                    "{:width$?} ",
                    &self[(x, y, West)],
                    width = unit_width,
                ));
            }
            str.push('\n');
        }

        str.push_str("     ");
        for x in 0..self.width {
            str.push_str(&format!(
                "{:width$?} ",
                &self[(x, self.height, North)],
                width = unit_width,
            ));
        }
        str.push('\n');

        str.push_str("    ");
        for x in 0..self.width {
            str.push_str(&format!(
                "{:<width$} ",
                x % (10usize.pow(unit_width as u32)),
                width = unit_width,
            ));
        }

        str.push('\n');
        str
    }
}

impl<T> std::ops::Index<Edge> for EdgeGrid<T> {
    fn index(&self, index: Edge) -> &T {
        self.edges
            .index(self.get_index(index.point.x, index.point.y, index.from))
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<Edge> for EdgeGrid<T> {
    fn index_mut(&mut self, index: Edge) -> &mut T {
        self.edges
            .index_mut(self.get_index(index.point.x, index.point.y, index.from))
    }
}

impl<T> std::ops::Index<(Point, Direction)> for EdgeGrid<T> {
    fn index(&self, index: (Point, Direction)) -> &T {
        self.edges
            .index(self.get_index(index.0.x, index.0.y, index.1))
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<(Point, Direction)> for EdgeGrid<T> {
    fn index_mut(&mut self, index: (Point, Direction)) -> &mut T {
        self.edges
            .index_mut(self.get_index(index.0.x, index.0.y, index.1))
    }
}

impl<T> std::ops::Index<(usize, usize, Direction)> for EdgeGrid<T> {
    fn index(&self, index: (usize, usize, Direction)) -> &T {
        self.edges.index(self.get_index(index.0, index.1, index.2))
    }

    type Output = T;
}

impl<T> std::ops::IndexMut<(usize, usize, Direction)> for EdgeGrid<T> {
    fn index_mut(&mut self, index: (usize, usize, Direction)) -> &mut T {
        self.edges
            .index_mut(self.get_index(index.0, index.1, index.2))
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

impl Orientation {
    pub fn before(&self) -> Direction {
        match self {
            Orientation::Horizontal => Direction::West,
            Orientation::Vertical => Direction::North,
        }
    }

    pub fn after(&self) -> Direction {
        match self {
            Orientation::Horizontal => Direction::East,
            Orientation::Vertical => Direction::South,
        }
    }
}

#[derive(Clone, Copy, Eq)]
pub struct Edge {
    pub point: Point,
    pub from: Direction,
}

impl Edge {
    pub fn normalized_tuple(&self) -> (Point, Direction) {
        match self.from {
            East => (self.point.right(), West),
            South => (self.point.down(), North),
            _ => (self.point, self.from),
        }
    }
}

impl PartialEq for Edge {
    fn eq(&self, other: &Self) -> bool {
        self.normalized_tuple().eq(&other.normalized_tuple())
    }
}

impl PartialOrd for Edge {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Edge {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.normalized_tuple().cmp(&other.normalized_tuple())
    }
}

impl Hash for Edge {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        let (point, from) = self.normalized_tuple();
        point.hash(state);
        from.hash(state);
    }
}

impl std::fmt::Debug for Edge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}): {}", self.point.x, self.point.y, self.from)
    }
}

pub struct Edges {
    pub height: usize,
    pub width: usize,
    pub x: usize,
    pub y: usize,
    pub orientation: Orientation,
}

impl Iterator for Edges {
    type Item = Edge;

    fn next(&mut self) -> Option<Self::Item> {
        if self.orientation == Horizontal {
            if self.x >= self.width + 1 {
                self.x = 0;
                self.y += 1;
            }

            if self.y >= self.height {
                self.x = 0;
                self.y = 0;
                self.orientation = Vertical;
            } else {
                if self.x == self.width {
                    return Some(Edge {
                        from: East,
                        point: Point::new(self.x - 1, self.y),
                    });
                } else {
                    return Some(Edge {
                        from: West,
                        point: Point::new(self.x, self.y),
                    });
                }
            }
        }

        if self.x >= self.width {
            self.x = 0;
            self.y += 1;
        }

        if self.y >= self.height + 1 {
            return None;
        }

        if self.y == self.height {
            return Some(Edge {
                from: South,
                point: Point::new(self.x, self.y - 1),
            });
        } else {
            return Some(Edge {
                from: North,
                point: Point::new(self.x, self.y),
            });
        }
    }
}

pub struct OuterEdges {
    pub height: usize,
    pub width: usize,
    pub i: usize,
    pub direction: Direction,
}

impl Iterator for OuterEdges {
    type Item = Edge;

    fn next(&mut self) -> Option<Self::Item> {
        match (self.i, self.direction) {
            (i, Direction::North) if i == self.width => {
                self.i = 0;
                self.direction = Direction::East;
            }
            (i, Direction::East) if i == self.height => {
                self.i = 0;
                self.direction = Direction::South;
            }
            (i, Direction::South) if i == self.width => {
                self.i = 0;
                self.direction = Direction::West;
            }
            (i, Direction::West) if i == self.height => {
                return Option::None;
            }
            (_, _) => (),
        }

        let edge = match self.direction {
            Direction::North => Edge {
                from: self.direction,
                point: Point::new(self.i, 0),
            },
            Direction::East => Edge {
                from: self.direction,
                point: Point::new(self.width - 1, self.i),
            },
            Direction::South => Edge {
                from: self.direction,
                point: Point::new(self.i, self.height - 1),
            },
            Direction::West => Edge {
                from: self.direction,
                point: Point::new(0, self.i),
            },
            _ => return Option::None,
        };

        self.i += 1;

        Some(edge)
    }
}
