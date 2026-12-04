use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::VecDeque;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  ",
        expected: 4277556,
    },
    Sample {
        part: Part::B,
        input: "123 328  51 64 \n 45 64  387 23 \n  6 98  215 314\n*   +   *   +  ",
        expected: 3263827,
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
    let lines: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(str::as_bytes).collect();
    let rows = lines.len();
    let cols = lines.iter().map(|l| l.len()).max().unwrap();
    let cell = |r: usize, c: usize| -> u8 {
        lines[r].get(c).copied().unwrap_or(b' ')
    };
    let mut total = 0usize;
    let mut c = 0;
    while c < cols {
        if (0..rows).all(|r| cell(r, c) == b' ') {
            c += 1;
            continue
        }
        let start = c;
        while c < cols && !(0..rows).all(|r| cell(r, c) == b' ') {
            c += 1;
        }
        let end = c;
        let op = (start..end)
            .map(|col| cell(rows - 1, col))
            .find(|&b| b == b'+' || b == b'*')
            .expect("Missing operator");
        let nums = (0..rows - 1).map(|r| {
            let mut val = 0usize;
            for col in start..end {
                let b = cell(r, col);
                if b.is_ascii_digit() {
                    val = val * 10 + (b - b'0') as usize;
                }
            }
            val
        });
        let eq_result: usize = match op {
            b'+' => nums.sum(),
            b'*' => nums.product(),
            _ => unreachable!()
        };
        total += eq_result;
    }
    Ok(total)
}

fn part_b(input: &str) -> Result<usize> {
    let lines: Vec<&[u8]> = input.lines().filter(|l| !l.is_empty()).map(str::as_bytes).collect();
    let rows = lines.len();
    let cols = lines.iter().map(|l| l.len()).max().unwrap();
    let cell = |r: usize, c: usize| -> u8 {
        lines[r].get(c).copied().unwrap_or(b' ')
    };
    let mut total = 0usize;
    let mut c = 0;
    while c < cols {
        if (0..rows).all(|r| cell(r, c) == b' ') {
            c += 1;
            continue
        }
        let start = c;
        while c < cols && !(0..rows).all(|r| cell(r, c) == b' ') {
            c += 1;
        }
        let end = c;
        let op = (start..end)
            .map(|col| cell(rows - 1, col))
            .find(|&b| b == b'+' || b == b'*')
            .expect("Missing operator");
        let nums = (start..end).rev().filter_map(|col| {
            let mut val = 0usize;
            let mut has_digit = false;
            for r in 0..rows - 1 {
                let b = cell(r, col);
                if b.is_ascii_digit() {
                    val = val * 10 + (b - b'0') as usize;
                    has_digit = true
                }
            }
            has_digit.then_some(val)
        });
        let eq_result: usize = match op {
            b'+' => nums.sum(),
            b'*' => nums.product(),
            _ => unreachable!()
        };
        total += eq_result;
    }
    Ok(total)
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
