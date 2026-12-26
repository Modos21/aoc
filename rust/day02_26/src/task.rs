use crate::task::Color::*;
use framework::Solution;
use std::convert::Infallible;
use std::fmt::Formatter;
use std::str::FromStr;

pub struct Day02;

#[derive(PartialOrd, PartialEq, Copy, Clone, Ord, Eq)]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl std::fmt::Debug for Color {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Red => "r",
                Orange => "o",
                Yellow => "y",
                Green => "g",
                Blue => "b",
                Violet => "v"
            }
        )
    }
}

pub struct Instructions(Vec<Color>);

impl FromStr for Instructions {
    type Err = Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut colors = vec![];

        for c in s.chars() {
            let color = match c {
                'r' => Red,
                'o' => Orange,
                'y' => Yellow,
                'g' => Green,
                'b' => Blue,
                'v' => Violet,
                _ => panic!("Found invalid char: '{c}'"),
            };

            colors.push(color);
        }

        Ok(Instructions(colors))
    }
}

impl Solution for Day02 {
    type ParsedInput = Instructions;
    type ResultType = u32;

    fn part_one(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let mut current_col = Red;
        let mut total_dist = 0u32;

        for color in input.0 {
            let dist = dist_to_color(&current_col, &color);
            total_dist += dist as u32;
            current_col = color;
        }

        Some(total_dist)
    }

    fn part_two(mut input: Self::ParsedInput) -> Option<Self::ResultType> {
        input
            .0
            .sort_unstable_by_key(|color| {
                let mut c = *color as u8;
                if c == 0 { c += 6 }
                std::cmp::Reverse(c)
            });

        let mut current_col = Red;
        let mut total_dist = 0u32;

        for color in input.0 {
            let dist = dist_to_color(&current_col, &color);
            total_dist += dist as u32;
            current_col = color;
        }

        Some(total_dist)
    }
}

pub fn dist_to_color(current: &Color, destination: &Color) -> u8 {
    let src = *current as i32;
    let dst = *destination as i32;

    let dist = ((dst + 6 - src) % 6) as u8;

    match dist {
        0 => 6,
        n => n,
    }
}
