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

        for y in 0..input.cols {
            for x in 0..input.rows {
                if !grid[x][y] {
                    continue;
                }

                squares += check_squares_from_pos(grid, (x, y), input.rows, input.cols);
            }
        }

        Some(squares)
    }

    fn part_two(_input: Self::ParsedInput) -> Option<Self::ResultType> {
        None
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
