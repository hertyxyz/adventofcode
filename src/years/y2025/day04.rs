use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::VecDeque;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.",
        expected: 13,
    },
    Sample {
        part: Part::B,
        input: "..@@.@@@@.\n@@@.@.@.@@\n@@@@@.@.@@\n@.@@@@..@.\n@@.@@@@.@@\n.@@@@@@@.@\n.@.@.@.@@@\n@.@@@.@@@@\n.@@@@@@@@.\n@.@.@@@.@.",
        expected: 43,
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
    let cols = grid[0].len();
    let mut matches = 0;
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != b'@' { continue; }
            let r_start = r.saturating_sub(1);
            let r_end = (r + 1).min(rows - 1);
            let c_start = c.saturating_sub(1);
            let c_end = (c + 1).min(cols - 1);
            let mut neighbours = 0;
            for nr in r_start..=r_end {
                for nc in c_start..=c_end {
                    if (nr != r || nc != c) && grid[nr][nc] == b'@' {
                        neighbours += 1;
                    }
                }
            }
            if neighbours < 4 {
                matches += 1;
            }
        }
    }
    Ok(matches)
}

fn part_b(input: &str) -> Result<usize> {
    // BFS Peeling (Cellular Automata)
    let mut grid: Vec<Vec<u8>> = input.lines().map(|l| l.as_bytes().to_vec()).collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let mut counts = vec![vec![0u8; cols]; rows];
    let mut queue = VecDeque::new();
    for r in 0..rows {
        for c in 0..cols {
            if grid[r][c] != b'@' { continue; }
            let mut n = 0;
            for nr in r.saturating_sub(1)..=(r+1).min(rows - 1) {
                for nc in c.saturating_sub(1)..=(c+1).min(cols - 1) {
                    if (nr != r || nc != c) && grid[nr][nc] == b'@' {
                        n += 1;
                    }
                }
            }
            counts[r][c] = n;
            if n < 4 {
                queue.push_back((r, c));
            }
        }
    }
    let mut removed = 0;
    while let Some((r, c)) = queue.pop_front() {
        if grid[r][c] != b'@' { continue; }
        grid[r][c] = b'.';
        removed += 1;
        for nr in r.saturating_sub(1)..=(r+1).min(rows-1) {
            for nc in c.saturating_sub(1)..=(c+1).min(cols-1) {
                if (nr != r || nc != c) && grid[nr][nc] == b'@' {
                    counts[nr][nc] -= 1;
                    if counts[nr][nc] == 3 {
                        queue.push_back((nr, nc));
                    }
                }
            }
        }
    }
    Ok(removed)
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
