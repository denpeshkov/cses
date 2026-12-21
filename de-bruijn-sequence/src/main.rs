//! https://cses.fi/problemset/task/1692

use std::io::{stdin, Read};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let n: usize = input.trim().parse().unwrap();

    let mut adj = vec![vec![]; 1 << (n - 1)];
    let mask = (1 << (n - 1)) - 1;
    for s in 0..1 << (n - 1) {
        // Example:
        // 0: [0,1]
        // 1: [2,3]
        // 2: [0,1]
        // 3: [2,3]
        adj[s].push(((s << 1) & mask, '0')); // 0 edge
        adj[s].push((((s << 1) + 1) & mask, '1')); // 1 edge
    }

    let mut out = Vec::with_capacity(1 << n);
    dfs(&mut adj, 0, &mut out);

    for c in out.iter() {
        print!("{}", c);
    }
    for _ in 0..n - 1 {
        print!("0");
    }
}

fn dfs(adj: &mut Vec<Vec<(usize, char)>>, s: usize, out: &mut Vec<char>) {
    while let Some((t, c)) = adj[s].pop() {
        dfs(adj, t, out);
        out.push(c); // Don't need to reverse.
    }
}
