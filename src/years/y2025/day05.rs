use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::VecDeque;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32",
        expected: 3,
    },
    Sample {
        part: Part::B,
        input: "3-5\n10-14\n16-20\n12-18\n\n1\n5\n8\n11\n17\n32",
        expected: 14,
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
    let (top, bottom) = input.trim().split_once("\n\n").unwrap();
    let mut ranges: Vec<(usize, usize)> = top.lines().map(|line| {
        let (a, b) = line.split_once('-').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    }).collect();
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut() {
            if start <= last.1.saturating_add(1) {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    Ok(bottom.lines().map(|line| line.trim().parse::<usize>().unwrap()).filter(|&n| {
        let idx = merged.partition_point(|&(start, _)| start <= n);
        idx > 0 && n <= merged[idx - 1].1
    }).count())
}

fn part_b(input: &str) -> Result<usize> {
    let (top, _) = input.trim().split_once("\n\n").unwrap();
    let mut ranges: Vec<(usize, usize)> = top.lines().map(|line| {
        let (a, b) = line.split_once('-').unwrap();
        (a.parse().unwrap(), b.parse().unwrap())
    }).collect();
    ranges.sort_unstable();
    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        if let Some(last) = merged.last_mut() {
            if start <= last.1.saturating_add(1) {
                last.1 = last.1.max(end);
                continue;
            }
        }
        merged.push((start, end));
    }
    Ok(merged.iter().map(|&(start, end)| end - start + 1).sum())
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
