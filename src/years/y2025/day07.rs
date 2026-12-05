use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::VecDeque;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............",
        expected: 21,
    },
    Sample {
        part: Part::B,
        input: ".......S.......\n...............\n.......^.......\n...............\n......^.^......\n...............\n.....^.^.^.....\n...............\n....^.^...^....\n...............\n...^.^...^.^...\n...............\n..^...^.....^..\n...............\n.^.^.^.^.^...^.\n...............",
        expected: 40,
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
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let cols = grid[0].len();
    let mut beams = vec![false; cols];
    let mut splits = 0;
    for row in grid {
        let mut next_beams = vec![false; cols];
        for c in 0..cols {
            match row[c] {
                b'S' => {
                    next_beams[c] = true;
                }
                b'^' if beams[c] => {
                    splits += 1;
                    if c > 0 {
                        next_beams[c - 1] = true;
                    }
                    if c + 1 < cols {
                        next_beams[c + 1] = true;
                    }
                }
                _ => {
                    if beams[c] { next_beams[c] = true; }
                }
            }
        }
        beams = next_beams;
    }
    Ok(splits)
}

fn part_b(input: &str) -> Result<usize> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let cols = grid[0].len();
    let mut ways = vec![0usize; cols];
    for row in grid {
        let mut next_ways = vec![0usize; cols];
        for c in 0..cols {
            match row[c] {
                b'S' => {
                    next_ways[c] += 1;
                }
                b'^' if ways[c] > 0 => {
                    if c > 0 {
                        next_ways[c - 1] += ways[c];
                    }
                    if c + 1 < cols {
                        next_ways[c + 1] += ways[c];
                    }
                }
                _ => {
                    next_ways[c] += ways[c];
                }
            }
        }
        ways = next_ways;
    }
    Ok(ways.iter().sum())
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
