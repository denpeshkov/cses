//! https://cses.fi/problemset/list/

use std::io::{stdin, Read};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || {
        (
            toks.next().unwrap().parse().unwrap(),
            toks.next().unwrap().parse().unwrap(),
        )
    };

    let (n, m): (usize, usize) = parse();
    let mut adj = vec![vec![]; n + 1];
    for e_idx in 1..=m {
        let (s, t) = parse();
        adj[s].push((t, e_idx));
        adj[t].push((s, e_idx));
    }

    for l in adj[1..].iter().map(|s| s.len()) {
        if l % 2 != 0 {
            println!("IMPOSSIBLE");
            return;
        }
    }

    let mut visited = vec![false; m + 1];
    let mut path = Vec::with_capacity(m);
    dfs(&mut adj, &mut visited, 1, &mut path);

    if path.len() != m + 1 {
        // Graph is disconnected
        println!("IMPOSSIBLE");
        return;
    }
    for n in path {
        print!("{n} ");
    }
}

fn dfs(
    adj: &mut Vec<Vec<(usize, usize)>>,
    visited: &mut Vec<bool>,
    s: usize,
    out: &mut Vec<usize>,
) {
    while let Some((t, e_idx)) = adj[s].pop() {
        if visited[e_idx] {
            continue;
        }
        visited[e_idx] = true;
        dfs(adj, visited, t, out);
    }
    out.push(s);
}
