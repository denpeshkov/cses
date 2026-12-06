//! https://cses.fi/problemset/task/1195

use std::{
    cmp::min,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse::<usize>().unwrap();

    let (n, m) = (parse(), parse());

    let mut edges = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        edges[s].push((t, w));
    }

    let mut dist = vec![(usize::MAX, usize::MAX); n + 1];
    dist[1] = (0, 0);
    for _ in 0..n {
        for s in 1..=n {
            for &(t, w) in &edges[s] {
                dist[t].0 = min(dist[t].0, dist[s].0.saturating_add(w));

                dist[t].1 = min(dist[t].1, dist[s].1.saturating_add(w));
                dist[t].1 = min(dist[t].1, dist[s].0.saturating_add(w / 2));
            }
        }
    }
    println!("{}", dist[n].1)
}
