use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashMap;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
        expected: 186276,
    },
    Sample {
        part: Part::B,
        input: "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76",
        expected: 193050,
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
    let mut counters: HashMap<usize, usize> = HashMap::new();
    input.lines().map(|l| l.parse::<usize>().expect("Invalid char in input file")).for_each(|l| {
        *counters.entry(l).or_insert(0) += 1;
    });
    let mut result: usize = 1;
    let mut v: Vec<_> = counters.iter().collect();
    v.sort_by(|a, b| b.1.cmp(a.1));
    v.iter().take(3).map(|(k, _)| *k).for_each(|k| result *= k);
    Ok(result)
}

fn part_b(input: &str) -> Result<usize> {
    let mut counters: HashMap<usize, usize> = HashMap::new();
    input.lines().map(|l| l.parse::<usize>().expect("Invalid char in input file")).for_each(|l| {
        *counters.entry(l).or_insert(0) += 1;
    });
    let mut result: usize = 1;
    let mut v: Vec<_> = counters.iter().collect();
    v.sort_by_key(|a| a.1);
    v.iter().take(3).map(|(k, _)| *k).for_each(|k| result *= k);
    Ok(result)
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
