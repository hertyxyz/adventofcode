use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashSet;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124",
        expected: 1227775554,
    },
    Sample {
        part: Part::B,
        input: "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124",
        expected: 4174379265,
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
    let mut matches = Vec::new();
    input.trim().split(',').for_each(|range| {
        let (a, b) = range.split_once('-').unwrap();
        let start: usize = a.trim().parse().unwrap();
        let end: usize = b.trim().parse().unwrap();

        for k in 1..=9 {
            let pow10 = 10usize.pow(k);
            let mult = pow10+1;
            let min_x = pow10/10;
            let max_x = pow10-1;
            let lo = min_x.max(start.div_ceil(mult));
            let hi = max_x.min(end / mult);
            if lo <= hi {
                matches.extend((lo..=hi).map(|x| x * mult));
            }
            if min_x * mult > end {
                break;
            }
        }
    });
    Ok(matches.iter().sum())
}

fn part_b(input: &str) -> Result<usize> {
    let mut matches = HashSet::new();
    input.trim().split(',').for_each(|range| {
        let (a, b) = range.split_once('-').unwrap();
        let start: usize = a.trim().parse().unwrap();
        let end: usize = b.trim().parse().unwrap();
        let max_digits = end.to_string().len() as u32;
        for k in 1..=(max_digits / 2) {
            let pow10 = 10usize.pow(k);
            let mut mult = pow10+1;
            let min_x = pow10/10;
            let max_x = pow10-1;
            for _r in 2..=(max_digits/k) {
                let lo = min_x.max(start.div_ceil(mult));
                let hi = max_x.min(end / mult);
                if lo <= hi {
                    matches.extend((lo..=hi).map(|x| x * mult));
                }
                match mult.checked_mul(pow10).and_then(|m| m.checked_add(1)) {
                    Some(next) if min_x.saturating_mul(next) <= end => mult = next,
                    _ => break
                }
            }
        }
    });
    Ok(matches.iter().sum())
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
