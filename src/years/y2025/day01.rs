use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashMap;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82",
        expected: 3,
    },
    Sample {
        part: Part::B,
        input: "L68\nL30\nR48\nL5\nR60\nL55\nL1\nL99\nR14\nL82",
        expected: 6,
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

enum Instruction {
    L(usize),
    R(usize),
    INVALID()
}

impl From<&str> for Instruction {
    fn from(input: &str) -> Self {
        let (dir, num) = input.trim().split_at(1);
        let val = num.trim().parse().expect("Invalid input");
        match dir {
            "L" => Self::L(val),
            "R" => Self::R(val),
            _ => Self::INVALID()
        }
    }
}

struct Dial( usize );

impl Dial {
    fn turn(&mut self, instruction: Instruction) -> usize {
        match instruction {
            Instruction::L(dist) => self.left(dist),
            Instruction::R(dist) => self.right(dist),
            Instruction::INVALID() => panic!("Invalid input")
        }
    }

    fn left(&mut self, dist: usize) -> usize {
        let mut hits = dist/100;
        let rem = dist % 100;
        if self.0>0 && rem>=self.0 { hits += 1 }
        self.0 = (self.0 as isize - dist as isize).rem_euclid(100) as usize;
        hits
    }

    fn right(&mut self, dist: usize) -> usize {
        let hits = (self.0 + dist) / 100;
        self.0 = (self.0 + dist) % 100;
        hits
    }
}

fn part_a(input: &str) -> Result<usize> {
    let mut dial = Dial(50);
    Ok(input.lines().map(Instruction::from).map(|a| {dial.turn(a); dial.0}).filter(|a| *a == 0).count())
}

fn part_b(input: &str) -> Result<usize> {
    let mut dial = Dial(50);
    Ok(input.lines().map(Instruction::from).map(|a| dial.turn(a)).sum())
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
