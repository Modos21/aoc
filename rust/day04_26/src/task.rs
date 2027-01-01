use crate::task::Color::{Blue, Empty, Green, Orange, Red, Violet, Yellow};
use core::slice::Chunks;
use framework::Solution;
use std::cmp::min;
use std::str::FromStr;

#[allow(unused)]
pub(crate) struct Day04;

#[allow(unused)]
pub(crate) struct Barcodes(Vec<Vec<Color>>);

#[allow(unused)]
#[derive(PartialEq, Copy, Clone)]
pub(crate) enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
    Empty
}

impl FromStr for Barcodes {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut codes = vec![];

        for line in s.lines() {
            let mut code = vec![];

            for char in line.chars() {
                let c = match char {
                    'r' => Red,
                    'o' => Orange,
                    'y' => Yellow,
                    'g' => Green,
                    'b' => Blue,
                    'v' => Violet,
                    '?' => Empty,
                    c => panic!("Unknown char found: '{c}'")
                };

                code.push(c);
            }

            codes.push(code);
        }

        Ok(Barcodes(codes))
    }
}

impl Solution for Day04 {
    type ParsedInput = Barcodes;
    type ResultType = u32;

    fn part_one(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let mut min_instructions = 0u32;
        let barcodes = input.0;
        
        for barcode in barcodes {
            min_instructions += smallest_fitting_chunk_size(&barcode);
        }

        Some(min_instructions)
    }

    fn part_two(input: Self::ParsedInput) -> Option<Self::ResultType> {
        let barcodes = input.0.into_iter()
            .flatten()
            .collect::<Vec<Color>>();

        let min_instructions = smallest_fitting_chunk_size(&barcodes);

        Some(min_instructions)
    }
}

/// Finds the smallest possible chunk size to split the color-array into chunks of equal coloring
/// Elements with the `Empty` color are considered to fit with any color (including `Empty` itself)
pub(crate) fn smallest_fitting_chunk_size(barcode: &[Color]) -> u32 {
    let max_len = barcode.len();

    for len in 1..max_len {
        let mut pattern = vec![Empty; len];
        let mut valid = true;

        for (i, &color) in barcode.iter().enumerate() {
            if color == Empty { continue }
            
            let idx = i % len;
            if pattern[idx] == Empty {
                pattern[idx] = color;
            } else if pattern[idx] != color {
                valid = false;
                break
            }
        }
        if valid {
            return len as u32
        }
    }

    max_len as u32
}