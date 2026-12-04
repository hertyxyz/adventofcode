use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashMap;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "987654321111111\n811111111111119\n234234234234278\n818181911112111",
        expected: 357,
    },
    Sample {
        part: Part::B,
        input: "987654321111111\n811111111111119\n234234234234278\n818181911112111",
        expected: 3121910778619,
    },
];

pub(crate) fn register(puzzles: &mut Vec<Puzzle>, year: u16, day: u8) {
    puzzles.extend([
        Puzzle {
            year,
            day,
            part: Part::A,
            solve: part_a,
            samples: SAMPLES,
        },
        Puzzle {
            year,
            day,
            part: Part::B,
            solve: part_b,
            samples: SAMPLES,
        },
    ]);
}

fn part_a(input: &str) -> Result<usize> {
    Ok(input.lines().map(|line| {
        let mut digits = line.trim().bytes().map(|b| (b - b'0') as usize);
        let mut first = digits.next().unwrap();
        let mut best = 0;
        for d in digits {
            best = best.max(first * 10 + d);
            first = first.max(d);
        }
        best
    }).sum())
}

fn part_b(input: &str) -> Result<usize> {
    Ok(input.lines().map(|line| {
        let bytes = line.trim().as_bytes();
        let mut to_drop = bytes.len() - 12;
        let mut stack: Vec<u8> = Vec::with_capacity(bytes.len());
        for &b in bytes {
            let d = b - b'0';
            while to_drop > 0 && stack.last().is_some_and(|&top| top < d) {
                stack.pop();
                to_drop -= 1;
            }
            stack.push(d);
        }
        stack.truncate(12);
        stack.into_iter().fold(0usize, |acc, d| acc * 10 + d as usize)
    }).sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_pass() {
        for sample in SAMPLES {
            let solve = match sample.part {
                Part::A => part_a,
                Part::B => part_b,
            };
            assert_eq!(solve(sample.input).unwrap(), sample.expected);
        }
    }
}
