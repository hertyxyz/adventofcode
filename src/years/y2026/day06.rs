use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::{HashMap, HashSet};

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3",
        expected: 6,
    },
    Sample {
        part: Part::B,
        input: "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3",
        expected: 120022,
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
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    input.trim().lines().for_each(|line| {
        let (l, r) = line.split_once('-').unwrap();
        let left = l.parse().unwrap();
        let right = r.split(',').map(|a| a.parse::<usize>().unwrap());
        for edge in right {
            graph.entry(left).or_default().insert(edge);
            graph.entry(edge).or_default().insert(left);
        }
    });
    let mut degrees: HashMap<usize, usize> = graph.iter().map(|(&k, v)| (k, v.len())).collect();
    while degrees.len() > 1 {
        let boundary: Vec<usize> = degrees.iter().filter_map(|(&node, &deg)| {
            (deg <= 3).then_some(node)
        }).collect();
        for node in boundary {
            degrees.remove(&node);
            for &nbr in &graph[&node] {
                if let Some(d) = degrees.get_mut(&nbr) {
                    *d -= 1;
                }
            }
        }
    }
    Ok(*degrees.keys().next().expect("Grid is not odd-sided (there is no center)"))
}

fn part_b(input: &str) -> Result<usize> {
    let mut graph: HashMap<usize, HashSet<usize>> = HashMap::new();
    input.trim().lines().for_each(|line| {
        let (l, r) = line.split_once('-').unwrap();
        let left = l.parse().unwrap();
        let right = r.split(',').map(|a| a.parse::<usize>().unwrap());
        for edge in right {
            graph.entry(left).or_default().insert(edge);
            graph.entry(edge).or_default().insert(left);
        }
    });
    let n = (graph.len() as f64).sqrt().round() as usize;
    assert_eq!(n * n, graph.len(), "Graph is not square");
    let mut grid = vec![vec![0usize; n]; n];
    let mut visited = HashSet::with_capacity(n * n);
    let corner = *graph.iter().find(|(_, n)| n.len() == 2).map(|(k, _)| k).unwrap();
    grid[0][0] = corner;
    visited.insert(corner);
    for c in 1..n {
        let prev = grid[0][c - 1];
        let next = *graph[&prev].iter().find(|&&nbr| {
            !visited.contains(&nbr) && graph[&nbr].len() <= 3
        }).unwrap();
        grid[0][c] = next;
        visited.insert(next);
    }
    for r in 1..n {
        for c in 0..n {
            let above = grid[r - 1][c];
            let below = *graph[&above].iter().find(|&&nbr| !visited.contains(&nbr)).unwrap();
            grid[r][c] = below;
            visited.insert(below);
        }
    }
    let mut pos = HashMap::with_capacity(n * n);
    for r in 0..n {
        for c in 0..n {
            pos.insert(grid[r][c], (r, c));
        }
    }
    let orient = |r: isize, c: isize, mode: usize| -> (isize, isize) {
        match mode {
            0 => (r, c),
            1 => (r, -c),
            2 => (-r, c),
            3 => (-r, -c),
            4 => (c, r),
            5 => (c, -r),
            6 => (-c, r),
            7 => (-c, -r),
            _ => unreachable!(),
        }
    };
    let anchors = if input.len() > 100 {[
        // Real input
        (1usize, (47isize, 30isize)),
        (2usize, (29isize, 59isize)),
        (3usize, (56isize, 35isize)),
    ]} else {[
        // Sample
        (1usize, (11isize, 20isize)),
        (2usize, (10isize, 22isize)),
        (3usize, (12isize, 20isize)),
    ]};
    let &(rt, ct) = if input.len() > 100 {
        // Real input
        &pos[&2026]
    } else {
        // Sample
        &pos[&7]
    };
    for mode in 0..8 {
        let (r1, c1) = pos[&anchors[0].0];
        let (x1, y1) = anchors[0].1;
        let (dr1, dc1) = orient(r1 as isize, c1 as isize, mode);
        let offset_x = x1-dr1;
        let offset_y = y1-dc1;
        let valid = anchors[1..].iter().all(|&(id, expected)| {
            let (r, c) = pos[&id];
            let (dr, dc) = orient(r as isize, c as isize, mode);
            (dr + offset_x, dc + offset_y) == expected 
        });
        if valid {
            let (drt, dct) = orient(rt as isize, ct as isize, mode);
            // I don't want to rewrite this to take string output, so shift row coord 4dp to the right,
            // effectively prepending it to the column output
            let row_shifted = (drt + offset_x) * 10000;
            return Ok((row_shifted + (dct + offset_y)) as usize);
        }
    }    
    panic!("no orientation matched all 3 anchor nodes");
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
