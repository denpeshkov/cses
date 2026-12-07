//! https://cses.fi/problemset/task/1197

use std::io::{stdin, Read};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse::<isize>().unwrap();

    let (n, m): (usize, usize) = (parse() as usize, parse() as usize);
    let mut edges = Vec::with_capacity(m);
    for _ in 0..m {
        let (s, t, w) = (parse() as usize, parse() as usize, parse());
        edges.push(((s, t), w));
    }

    let mut dist = vec![isize::MAX; n + 1];
    dist[1] = 0; // We can start with any vertex.
    let mut parent = (0..=n).collect::<Vec<_>>();
    for _ in 0..n - 1 {
        for &((s, t), w) in &edges {
            let d = dist[s].saturating_add(w);
            if d < dist[t] {
                dist[t] = d;
                parent[t] = s;
            }
        }
    }
    for &((s, mut t), w) in &edges {
        if dist[s].saturating_add(w) < dist[t] {
            parent[t] = s;
            // Walk back `n`-1 steps so `t` is guaranteed to be inside the negative cycle.
            // Otherwise `t` might only be reachable from the cycle, not isnide it.
            for _ in 0..n - 1 {
                t = parent[t];
            }

            let mut v = t;
            let mut cycle = vec![v];
            loop {
                v = parent[v];
                cycle.push(v);
                if v == t {
                    break;
                }
            }
            cycle.reverse();

            println!("YES");
            for v in cycle {
                print!("{v} ");
            }
            return;
        }
    }
    println!("NO");
}
