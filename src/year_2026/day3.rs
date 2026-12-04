use crate::common::grid_board::Xy;
use crate::common::parsing::read_grid_board;

use log::debug;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Empty,
    Tree,
}

impl TryInto<char> for Cell {
    fn try_into(self) -> Result<char, Self::Error> {
        match self {
            Cell::Empty => Ok('.'),
            Cell::Tree => Ok('#'),
        }
    }
    type Error = (); // No error possible in this conversion
}

impl TryFrom<char> for Cell {
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Cell::Empty),
            '#' => Ok(Cell::Tree),
            _ => Err(()),
        }
    }
    type Error = ();
}

fn xy_cmp(a: &Xy, b: &Xy) -> std::cmp::Ordering {
    match a.y.cmp(&b.y) {
        std::cmp::Ordering::Equal => a.x.cmp(&b.x),
        ord => ord,
    }
}

pub fn solve(source: Option<String>) -> (i32, i32) {
    let board = read_grid_board::<Cell>(source);
    let tree_locs = board.coords_of(Cell::Tree);
    let mut aligned_square_count = 0;
    let mut square_count = 0;
    for first_corner in tree_locs.iter() {
        for second_corner in tree_locs.iter() {
            let delta = second_corner - first_corner;
            if xy_cmp(&delta, &Xy::new(0, 0)) != std::cmp::Ordering::Greater {
                continue;
            }
            let tdelta = Xy::new(-delta.y, delta.x);
            debug!("first_corner: {:?}, second_corner: {:?}, delta: {:?}, tdelta: {:?}", first_corner, second_corner, delta, tdelta);
            if xy_cmp(&tdelta, &Xy::new(0, 0)) != std::cmp::Ordering::Greater {
                continue;
            }
            let third_corner = first_corner + tdelta;
            let fourth_corner = second_corner + tdelta;
            if board.maybe_at(third_corner) == Some(Cell::Tree) &&
               board.maybe_at(fourth_corner) == Some(Cell::Tree) {
                debug!("Square found: ({:?}, {:?}, {:?}, {:?}))", first_corner, second_corner, third_corner, fourth_corner);
                debug!("  delta: {:?}, tdelta: {:?}", delta, tdelta);
                square_count += 1;
                if delta.y == 0 {
                    aligned_square_count += 1;
                }
            }
        }
    }
    (aligned_square_count, square_count)
}

pub fn solution_a(source: Option<String>) -> i64 {
    solve(source).0 as i64
}

pub fn solution_b(source: Option<String>) -> i64 {
    solve(source).1 as i64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::test_helpers::TestDataConfig;
    use test_log::test as test;

    const CONFIG: TestDataConfig = TestDataConfig {
        year: 2026,
        day: 3,
        single_example: true,
        single_test_data: true,
    };

    #[test]
    pub fn test_example_a() {
        let result = solution_a(Some(CONFIG.example_a_filename()));
        assert_eq!(result, 5);
    }

    #[test]
    pub fn test_test_a() {
        let result = solution_a(Some(CONFIG.test_a_filename()));
        assert_eq!(result, 340);
    }

    #[test]
    pub fn test_example_b() {
        let result = solution_b(Some(CONFIG.example_b_filename()));
        assert_eq!(result, 6);
    }

    #[test]
    pub fn test_test_b() {
        let result = solution_b(Some(CONFIG.test_b_filename()));
        assert_eq!(result, 1353);
    }
}
