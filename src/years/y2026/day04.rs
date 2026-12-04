use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashMap;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???",
        expected: 16,
    },
    Sample {
        part: Part::B,
        input: "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        expected: 16,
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
        let bytes = line.trim().as_bytes();
        let n = bytes.len();
        'period: for k in 1..=n {
            for r in 0..k {
                let mut expected: Option<u8> = None;
                let mut idx = r;
                while idx < n {
                    let ch = bytes[idx];
                    if ch != b'?' {
                        match expected {
                            None => expected = Some(ch),
                            Some(prev) if prev != ch => continue 'period,
                            _ => {}
                        }
                    }
                    idx += k
                }
            }
            return k;
        }
        n
    }).sum())
}

fn part_b(input: &str) -> Result<usize> {
    // hell yeah, 2 for 1
    let joined = input.replace('\n', "");
    part_a(&joined)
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
