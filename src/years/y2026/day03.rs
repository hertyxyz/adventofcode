use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashMap;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "#.#.#\n.....\n#.#.#\n.....\n#.#.#",
        expected: 5,
    },
    Sample {
        part: Part::B,
        input: "..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..",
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

fn part_a(input: &str) -> Result<usize> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let rows = grid.len();
    let row_hashes: Vec<Vec<usize>> = grid.iter().map(|row| {
        row.iter().enumerate().filter_map(|(c, &b)| (b == b'#').then_some(c)).collect()
    }).collect();
    let mut count = 0;
    for (r, cols) in row_hashes.iter().enumerate() {
        for i in 0..cols.len() {
            let c1 = cols[i];
            for &c2 in &cols[i + 1..] {
                let d = c2 - c1;
                if r + d >= rows {
                    break;
                }
                if grid[r + d][c1] == b'#' && grid[r + d][c2] == b'#' {
                    count +=1;
                }
            }
        }
    }
    Ok(count)
}

fn part_b(input: &str) -> Result<usize> {
    let grid: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let rows = grid.len() as isize;
    let cols = grid[0].len() as isize;
    let mut hashes = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &b) in row.iter().enumerate() {
            if b == b'#' {
                hashes.push((r as isize, c as isize));
            }
        }
    }
    let is_hash = |r: isize, c: isize| -> bool {
        r >= 0 && r < rows && c >= 0 && c < cols && grid[r as usize][c as usize] == b'#'
    };
    let mut count = 0;
    for &(r1, c1) in &hashes {
        for &(r2, c2) in &hashes {
            let dr = r2 - r1;
            let dc = c2 - c1;
            if dr > 0 && dc >= 0 {
                let r3 = r2 - dc;
                let c3 = c2 + dr;
                let r4 = r1 - dc;
                let c4 = c1 + dr;
                if is_hash(r3, c3) && is_hash(r4, c4) {
                    count += 1;
                }
            }
        }
    }
    Ok(count)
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
