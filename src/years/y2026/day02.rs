use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashMap;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "obbvb",
        expected: 16,
    },
    Sample {
        part: Part::B,
        input: "roygbvroygbvroygbv",
        expected: 103,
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

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum Waypoint {
    R, O, Y, G, B, V, INVALID
}

impl From<char> for Waypoint {
    fn from(value: char) -> Self {
        match value {
            'r' => Self::R,
            'o' => Self::O,
            'y' => Self::Y,
            'g' => Self::G,
            'b' => Self::B,
            'v' => Self::V,
            a => {
                println!("Read invalid char: {:?}", a);
                Self::INVALID
            }
        }
    }
}

impl Waypoint {
    fn distance_to(&self, other: Self) -> usize{
        let steps = ((other as isize) - (*self as isize)).rem_euclid(6) as usize;
        match steps {
            0 => 6usize,
            a => a as usize
        }
    }
}

fn part_a(input: &str) -> Result<usize> {
    let mut distance = 0usize;
    let mut current = Waypoint::R;
    input.trim().chars().map(Waypoint::from).for_each(|instruction| {
        assert_ne!(instruction, Waypoint::INVALID, "Found invalid character in input file");
        distance += current.distance_to(instruction);
        current = instruction;
    });
    Ok(distance)
}

fn part_b(input: &str) -> Result<usize> {
    let mut distance = 0usize;
    let mut current = Waypoint::R;
    let mut counters = [0usize; 6];
    input.trim().chars().map(Waypoint::from).for_each(|instruction| {
        assert_ne!(instruction, Waypoint::INVALID, "Found invalid character in input file");
        counters[instruction as usize] += 1;
    });
    ([ // Reverse order to maximize distance score
        Waypoint::R, Waypoint::V, Waypoint::B, Waypoint::G, Waypoint::Y, Waypoint::O
    ]).into_iter().for_each(|waypoint| {
        let count = counters[waypoint as usize];
        if count <= 0 { return; }
        // Add distance to next letter (should be 5 unless a letter is missing)
        distance += current.distance_to(waypoint);
        distance += (count - 1) * 6;
        current = waypoint;
    });
    Ok(distance)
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
