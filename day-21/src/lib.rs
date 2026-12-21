use std::collections::BinaryHeap;

use fxhash::FxHashMap as HashMap;
use shared::{parse::Parsable, points::directions::Direction, *};

extern crate shared;

pub const _INPUT: &'static str = include_str!("_input.txt");

pub fn part_1(_input: &str) -> Solution {
    solve(_input, 4).into()
}

fn solve(input: &str, layers: usize) -> usize {
    let mut cache = HashMap::default();
    let world = World {
        dirpad: dirpad(),
        keypad: keypad(),
        human_layer: (layers - 1) as u8,
    };
    let codes = parse(input);

    let mut result = 0;

    for code in codes.iter() {
        result += shortest_sequence(code, &mut cache, &world) * code.numeric;
    }
    result
}

fn shortest_sequence(
    code: &Code,
    cache: &mut HashMap<(u8, u8, u8), usize>,
    world: &World,
) -> usize {
    let mut prev = A;
    let mut score = 0;
    for &next in code.input.iter() {
        score += go(prev, next, 0, cache, world);
        prev = next;
    }

    score
}

pub fn part_2(_input: &str) -> Solution {
    solve(_input, 27).into()
}

fn parse(input: &str) -> Vec<Code> {
    input
        .lines()
        .map(|line| Code {
            input: line
                .bytes()
                .map(|byte| match byte {
                    b'A' => A,
                    d => NUMPAD[(d - b'0') as usize],
                })
                .collect(),
            numeric: line.bytes().next_number().unwrap_or(1),
        })
        .collect()
}

fn go(
    from: u8,
    to: u8,
    layer: u8,
    cache: &mut HashMap<(u8, u8, u8), usize>,
    world: &World,
) -> usize {
    if layer == world.human_layer || from == to {
        return 1;
    }

    if let Some(cached_cost) = cache.get(&(from, to, layer)) {
        return *cached_cost;
    }

    let graph = if layer == 0 {
        &world.keypad
    } else {
        &world.dirpad
    };

    let mut costs = vec![vec![usize::MAX; 11]; 11];
    let mut queue = BinaryHeap::new();

    costs[from as usize][A as usize] = 0;
    queue.push(State {
        cost: 0,
        current: from,
        top: A,
    });

    while let Some(state) = queue.pop() {
        if state.current == to && state.top == A {
            cache.insert((from, to, layer), state.cost);
            return state.cost;
        }

        let cost = costs[state.current as usize][state.top as usize];
        if cost != state.cost {
            continue;
        }

        if state.current == to {
            queue.push(State {
                cost: state.cost + go(state.top, A, layer + 1, cache, world),
                current: state.current,
                top: A,
            });
        } else {
            for &next in graph[state.current as usize].neighbours.iter() {
                let next_top = KEYPAD[next.0 as usize];

                if costs[next.1 as usize][next_top as usize] > cost {
                    let next_cost = cost + go(state.top, next_top, layer + 1, cache, world);
                    if costs[next.1 as usize][next_top as usize] > next_cost {
                        costs[next.1 as usize][next_top as usize] = next_cost;
                        queue.push(State {
                            cost: next_cost,
                            current: next.1,
                            top: next_top,
                        });
                    }
                }
            }
        }
    }

    panic!("found no result at: {}, {}, {}", from, to, layer)
}

#[derive(PartialEq, Eq)]
struct State {
    cost: usize,
    current: u8,
    top: u8,
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .cost
            .cmp(&self.cost)
            .then(other.current.cmp(&self.current))
            .then(other.top.cmp(&self.top))
    }
}

struct Code {
    input: Vec<u8>,
    numeric: usize,
}

#[derive(Debug)]
struct Node {
    neighbours: Vec<(Direction, u8)>,
}

const A: u8 = 0;
const KEYPAD: [u8; 4] = [1, 2, 3, 4];
const NUMPAD: [u8; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

fn dirpad() -> Vec<Node> {
    vec![
        Node {
            // A
            neighbours: vec![
                (Direction::West, KEYPAD[Direction::North as usize]),
                (Direction::South, KEYPAD[Direction::East as usize]),
            ],
        },
        Node {
            // Up
            neighbours: vec![
                (Direction::East, A),
                (Direction::South, KEYPAD[Direction::South as usize]),
            ],
        },
        Node {
            // Right
            neighbours: vec![
                (Direction::North, A),
                (Direction::West, KEYPAD[Direction::South as usize]),
            ],
        },
        Node {
            // Down
            neighbours: vec![
                (Direction::West, KEYPAD[Direction::West as usize]),
                (Direction::North, KEYPAD[Direction::North as usize]),
                (Direction::East, KEYPAD[Direction::East as usize]),
            ],
        },
        Node {
            // Left
            neighbours: vec![(Direction::East, KEYPAD[Direction::South as usize])],
        },
    ]
}

fn keypad() -> Vec<Node> {
    vec![
        Node {
            neighbours: vec![(Direction::West, NUMPAD[0]), (Direction::North, NUMPAD[3])],
        },
        Node {
            neighbours: vec![(Direction::North, NUMPAD[2]), (Direction::East, A)],
        },
        Node {
            neighbours: vec![(Direction::North, NUMPAD[4]), (Direction::East, NUMPAD[2])],
        },
        Node {
            neighbours: vec![
                (Direction::North, NUMPAD[5]),
                (Direction::East, NUMPAD[3]),
                (Direction::South, NUMPAD[0]),
                (Direction::West, NUMPAD[1]),
            ],
        },
        Node {
            neighbours: vec![
                (Direction::North, NUMPAD[6]),
                (Direction::South, A),
                (Direction::West, NUMPAD[2]),
            ],
        },
        Node {
            neighbours: vec![
                (Direction::North, NUMPAD[7]),
                (Direction::East, NUMPAD[5]),
                (Direction::South, NUMPAD[1]),
            ],
        },
        Node {
            neighbours: vec![
                (Direction::North, NUMPAD[8]),
                (Direction::East, NUMPAD[6]),
                (Direction::South, NUMPAD[2]),
                (Direction::West, NUMPAD[4]),
            ],
        },
        Node {
            neighbours: vec![
                (Direction::North, NUMPAD[9]),
                (Direction::South, NUMPAD[3]),
                (Direction::West, NUMPAD[5]),
            ],
        },
        Node {
            neighbours: vec![(Direction::East, NUMPAD[8]), (Direction::South, NUMPAD[4])],
        },
        Node {
            neighbours: vec![
                (Direction::East, NUMPAD[9]),
                (Direction::South, NUMPAD[5]),
                (Direction::West, NUMPAD[7]),
            ],
        },
        Node {
            neighbours: vec![(Direction::South, NUMPAD[6]), (Direction::West, NUMPAD[8])],
        },
    ]
}

struct World {
    pub dirpad: Vec<Node>,
    pub keypad: Vec<Node>,
    pub human_layer: u8,
}

#[cfg(test)]
mod part_1_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(include_str!("_test.txt"), 126384)]
    fn example_input(input: &str, expected: usize) {
        assert_eq!(part_1(input), expected.into());
    }

    #[test_case(188398)]
    fn real_input(expected: usize) {
        assert_eq!(part_1(_INPUT), expected.into());
    }

    #[test_case("AAA", 10, 3)]
    #[test_case("00A", 2, 5)]
    #[test_case("99A", 2, 9)]
    #[test_case("029A", 1, 4)]
    #[test_case("029A", 2, 12)]
    #[test_case("029A", 3, 28)]
    #[test_case("029A", 4, 68)]
    #[test_case("456A", 4, 64)]
    #[test_case("379A", 4, 64)]
    #[test_case("159A", 4, 82)]
    #[test_case("375A", 4, 70)]
    #[test_case("613A", 4, 62)]
    #[test_case("894A", 4, 78)]
    #[test_case("080A", 4, 60)]
    fn sequence_tests(input: &str, layers: usize, expected: usize) {
        let code = &parse(input)[0];
        let mut cache = HashMap::default();
        let world = &World {
            dirpad: dirpad(),
            keypad: keypad(),
            human_layer: (layers - 1) as u8,
        };

        assert_eq!(shortest_sequence(&code, &mut cache, world), expected);
    }
}

#[cfg(test)]
mod part_2_tests {
    use crate::*;
    use test_case::test_case;

    #[test_case(230049027535970)]
    fn real_input(expected: usize) {
        assert_eq!(part_2(_INPUT), expected.into());
    }
}
