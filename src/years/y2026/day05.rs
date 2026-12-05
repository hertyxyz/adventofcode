use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashSet;
use std::collections::VecDeque;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "[9] [*9] [/2] [1->9] [oct] [bksp]",
        expected: 4268,
    },
    Sample {
        part: Part::B,
        input: "[9] [*9] [/2] [1->9] [oct] [bksp]",
        expected: 35332647,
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

#[derive(Clone, Debug)]
enum Button {
    Append(usize, usize),
    Mul(usize),
    Div(usize),
    Replace(String, String),
    Oct,
    Bksp
}

impl Button {
    fn from_string(input: &str) -> Self {
        let inner = input.trim().trim_start_matches('[').trim_end_matches(']');
        if inner == "oct" { Self::Oct }
        else if inner == "bksp" { Self::Bksp }
        else if let Some(n) = inner.strip_prefix('*') { Self::Mul(n.parse().unwrap()) }
        else if let Some(n) = inner.strip_prefix('/') { Self::Div(n.parse().unwrap()) }
        else if let Some((a, b)) = inner.split_once("->") { Self::Replace(a.to_string(), b.to_string()) }
        else {
            let val: usize = inner.parse().unwrap();
            let mult = 10usize.pow(inner.len() as u32);
            Self::Append(val, mult)
        }
    }

    fn apply(&self, val: usize) -> usize {
        match self {
            Self::Append(a, b) => val * b + a,
            Self::Mul(a) => val * a,
            Self::Div(a) => val / a,
            Self::Replace(a, b) => val.to_string().replace(a, b).parse().unwrap(),
            Self::Oct => format!("{val:o}").parse().unwrap(),
            Self::Bksp => val / 10,
        }
    }

    fn apply_bounded(&self, val: usize) -> Option<usize> {
        let next = self.apply(val);
        (next <= 9999).then_some(next as usize)
    }
}

fn part_a(input: &str) -> Result<usize> {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::from_string).collect();
    let mut states = HashSet::from([0usize]);
    for _ in 0..3 {
        let mut next_states = HashSet::new();
        for &val in &states {
            for btn in &buttons {
                next_states.insert(btn.apply(val));
            }
        }
        states = next_states;
    }
    Ok(states.iter().sum())
}

fn part_b(input: &str) -> Result<usize> {
    let buttons: Vec<Button> = input.split_whitespace().map(Button::from_string).collect();
    // BFS with visited array
    let mut visited = [false; 10000];
    let mut queue = VecDeque::new();
    visited[0] = true;
    queue.push_back(0);
    while let Some(curr) = queue.pop_front() {
        for btn in &buttons {
            if let Some(next) = btn.apply_bounded(curr) {
                if !visited[next] {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }
    }
    Ok(visited.iter().enumerate().filter_map(|(num, &seen)| seen.then_some(num)).sum())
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
