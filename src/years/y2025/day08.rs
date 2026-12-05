use crate::{Part, Puzzle, Sample};
use anyhow::{Context, Result};
use std::collections::HashMap;

const SAMPLES: &[Sample] = &[
    Sample {
        part: Part::A,
        input: "162,817,812\n57,618,57\n906,360,560\n592,479,940\n352,342,300\n466,668,158\n542,29,236\n431,825,988\n739,650,466\n52,470,668\n216,146,977\n819,987,18\n117,168,530\n805,96,715\n346,949,466\n970,615,88\n941,993,340\n862,61,35\n984,92,344\n425,690,689",
        expected: 40,
    },
    Sample {
        part: Part::B,
        input: "162,817,812\n57,618,57\n906,360,560\n592,479,940\n352,342,300\n466,668,158\n542,29,236\n431,825,988\n739,650,466\n52,470,668\n216,146,977\n819,987,18\n117,168,530\n805,96,715\n346,949,466\n970,615,88\n941,993,340\n862,61,35\n984,92,344\n425,690,689",
        expected: 25272,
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

struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>
}

impl UnionFind {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn find(&mut self, x: usize) -> usize {
        if self.parent[x] != x {
            self.parent[x] = self.find(self.parent[x]); //path compression
        }
        self.parent[x]
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb { return false; } // already the same circuit
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        true
    }
}

fn part_a(input: &str) -> Result<usize> {
    let points: Vec<[isize; 3]> = input.lines().map(|line| {
        let mut it = line.trim().split(',').map(|n| n.trim().parse::<isize>().unwrap());
        [it.next().unwrap(), it.next().unwrap(), it.next().unwrap()]
    }).collect();
    let n = points.len();
    let connections = if n <= 20 { 10 } else { 1000 }; // check if we're using the sample or real data
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in (i+1)..n {
            let dx = points[i][0] - points[j][0];
            let dy = points[i][1] - points[j][1];
            let dz = points[i][2] - points[j][2];
            let dist_sq = dx * dx + dy * dy + dz * dz;
            edges.push((dist_sq, i, j));
        }
    }
    let k = edges.len().min(connections);
    if k > 0 {
        edges.select_nth_unstable_by_key(k - 1, |e| e.0);
    }
    let mut uf = UnionFind::new(n);
    for &(_, u, v) in &edges[..k] {
        uf.union(u, v);
    }
    let mut sizes: Vec<usize> = (0..n)
        .filter(|&i| uf.parent[i] == i)
        .map(|i| uf.size[i])
        .collect();
    sizes.sort_unstable_by(|a, b| b.cmp(a));
    Ok(sizes.iter().take(3).product())
}

fn part_b(input: &str) -> Result<usize> {
    // kruskal MST
    let points: Vec<[isize; 3]> = input.lines().map(|line| {
        let mut it = line.trim().split(',').map(|n| n.trim().parse::<isize>().unwrap());
        [it.next().unwrap(), it.next().unwrap(), it.next().unwrap()]
    }).collect();
    let n = points.len();
    let mut edges = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in (i+1)..n {
            let dx = points[i][0] - points[j][0];
            let dy = points[i][1] - points[j][1];
            let dz = points[i][2] - points[j][2];
            let dist_sq = dx * dx + dy * dy + dz * dz;
            edges.push((dist_sq, i, j));
        }
    }
    edges.sort_unstable_by_key(|e| e.0);
    let mut uf = UnionFind::new(n);
    let mut components = n;
    for (_, u, v) in edges {
        if uf.union(u, v) {
            components -= 1;
            if components == 1 {
                // last 2 nodes
                return Ok((points[u][0] * points[v][0]) as usize);
            }
        }
    }
    unreachable!("Graph could not be connected")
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
