//! https://cses.fi/problemset/task/1196

use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m, k) = (parse(), parse(), parse());
    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        adj[s].push((t, w));
    }

    let mut dist = vec![Vec::with_capacity(k); n + 1];
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0, 1))); // (distance, vertex)

    while let Some(Reverse((d, v))) = pq.pop() {
        if dist[v].len() == k {
            continue;
        }
        dist[v].push(d);

        for &(t, w) in &adj[v] {
            if dist[t].len() < k {
                pq.push(Reverse((d + w, t)));
            }
        }
    }
    for d in &dist[n] {
        print!("{d} ");
    }
}
