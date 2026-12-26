use framework::Solution;
use std::convert::Infallible;
use std::fmt::{Debug, Formatter};
use std::str::FromStr;

#[allow(unused)]
pub struct Day03;

pub struct Grid {
    pub grid: Vec<Vec<bool>>,
    pub rows: usize,
    pub cols: usize,
}

impl FromStr for Grid {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let rows = s.lines().count();
        let cols = s.lines().next().unwrap().chars().count();

        let mut grid: Vec<Vec<bool>> = vec![vec![false; rows]; cols];

        for (y, line) in s.lines().enumerate() {
            for (x, char) in line.trim().chars().enumerate() {
                grid[x][y] = match char {
                    '.' => false,
                    '#' => true,
                    c => panic!("unexpected char found: `{c:?}`"),
                };
            }
        }

        Ok(Grid { grid, rows, cols })
    }
}

impl Debug for Grid {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for y in 0..self.rows {
            for x in 0..self.cols {
                write!(
                    f,
                    "{}",
                    match self.grid[x][y] {
                        true => '#',
                        false => '.',
                    }
                )?;
            }
            writeln!(f)?;
        }
        writeln!(f)?;
        Ok(())
    }
}

impl Solution for Day03 {
    type ParsedInput = Grid;
    type ResultType = u32;

    fn part_one(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let grid = &input.grid;
        let mut squares = 0u32;

        //println!("{:?}", input);

        for y in 0..input.cols - 1 {
            for x in 0..input.rows - 1 {
                if !grid[x][y] {
                    continue;
                }

                squares += check_squares_from_pos(grid, (x, y), input.rows, input.cols);
            }
        }

        Some(squares)
    }

    fn part_two(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let grid = &input.grid;
        let mut squares = 0u32;

        for y in 0..input.cols - 1 {
            for x in 0..input.rows - 1 {
                if !grid[x][y] {
                    continue;
                }

                squares += check_all_squares_from_pos(grid, (x, y), input.rows, input.cols);
            }
        }

        Some(squares)
    }
}

/// Checks if there are 'true' in each corner from the given upper left corner
/// and the given sidelength
pub fn check_square(grid: &[Vec<bool>], pos: (usize, usize), side_len: usize) -> bool {
    grid[pos.0][pos.1]
        && grid[pos.0 + side_len][pos.1]
        && grid[pos.0][pos.1 + side_len]
        && grid[pos.0 + side_len][pos.1 + side_len]
}

pub fn check_squares_from_pos(
    grid: &[Vec<bool>],
    pos: (usize, usize),
    rows: usize,
    cols: usize,
) -> u32 {
    let mut squares = 0;

    for n in 1..(cols - pos.0).min(rows - pos.1) {
        if check_square(grid, pos, n) {
            squares += 1;
        }
    }

    squares
}

pub fn check_all_squares_from_pos(
    grid: &[Vec<bool>],
    pos: (usize, usize),
    rows: usize,
    cols: usize,
) -> u32 {
    let mut squares = 0;

    for y in 0..(rows - pos.1) {
        for x in 1..(cols - pos.0) {
            let offset = (x, y);
            if check_rotated_square(grid, pos, offset, rows, cols) {
                squares += 1;
            }
        }
    }

    squares
}

pub fn check_rotated_square(
    grid: &[Vec<bool>],
    pos: (usize, usize),
    offset: (usize, usize),
    rows: usize,
    cols: usize,
) -> bool {
    // we don't want the 'top' side to go straight down, since we'd end up finding
    // grid-aligned squares to the left of pos which are already covered by positions
    // further left with their square going to the right
    if offset.0 == 0 {
        return false;
    }

    let x1: i32 = pos.0 as i32;
    let y1: i32 = pos.1 as i32;
    let x2: i32 = offset.0 as i32;
    let y2: i32 = offset.1 as i32;
    let max_x: i32 = cols as i32;
    let max_y: i32 = rows as i32;

    // in addition to checking the corners at the correct offsets, we also need to check the bounds

    // top right OOB to the right
    if x1 + x2 >= max_x

    // top right OOB to the bottom
    || y1 + y2 >= max_y

    // bottom left OOB to the left
    || (x1 - y2) < 0

    // bottom right OOB to the left
    || (x1 + x2 - y2) < 0
    || (y1 + x2 + y2) < 0

    // bottom right OOB to the bottom
    || y1 + x2 + y2 >= max_y {
        return false;
    }

    // upper left corner
    grid[pos.0][pos.1]
    // upper right corner
    && grid[pos.0 + offset.0][pos.1 + offset.1]
    // lower left corner
    && grid[pos.0 - offset.1][pos.1 + offset.0]
    // lower right corner (diagonal from pos)
    && grid[pos.0 + offset.0 - offset.1][pos.1 + offset.0 + offset.1]
}
