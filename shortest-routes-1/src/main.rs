//! https://cses.fi/problemset/task/1671

use std::{
    collections::BinaryHeap,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m) = (parse(), parse());
    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        adj[s].push(EW(t, w));
    }

    let mut dist = vec![usize::MAX; n + 1];
    let mut pq = BinaryHeap::with_capacity(n);
    dist[1] = 0;
    pq.push(EW(1, 0));
    while let Some(EW(v, d)) = pq.pop() {
        if dist[v] < d {
            continue;
        }
        for &EW(t, w) in &adj[v] {
            if dist[v] + w < dist[t] {
                dist[t] = dist[v] + w;
                pq.push(EW(t, dist[t]));
            }
        }
    }
    for d in &dist[1..] {
        print!("{d} ");
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EW(usize, usize);

impl Ord for EW {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.1.cmp(&self.1).then(other.0.cmp(&self.0))
    }
}
impl PartialOrd for EW {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
