//! https://cses.fi/problemset/task/1671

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

    let (n, m) = (parse(), parse());
    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        adj[s].push((t, w));
    }

    let mut dist = vec![usize::MAX; n + 1];
    let mut pq = BinaryHeap::with_capacity(n);
    dist[1] = 0;
    pq.push(Reverse((0, 1))); // (weight, vertex)
    while let Some(Reverse((d, v))) = pq.pop() {
        if d > dist[v] {
            continue;
        }
        for &(t, w) in &adj[v] {
            if d + w < dist[t] {
                dist[t] = d + w;
                pq.push(Reverse((dist[t], t)));
            }
        }
    }
    for d in &dist[1..] {
        print!("{d} ");
    }
}
