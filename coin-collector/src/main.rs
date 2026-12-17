//! https://cses.fi/problemset/task/1686

use std::{
    cmp::max,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m) = (parse(), parse());

    let mut coins = vec![0; n + 1];
    for s in 1..=n {
        coins[s] = parse();
    }

    // Build the adjacency list and the transposed adjacency list.
    let mut adj = vec![vec![]; n + 1];
    let mut adj_t = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t) = (parse(), parse());
        adj[s].push(t);
        adj_t[t].push(s);
    }

    // Find SCC using Kosaraju.
    let mut visited = vec![false; n + 1];
    let mut out = Vec::with_capacity(m);
    for s in 1..=n {
        if visited[s] {
            continue;
        }
        dfs1(&adj, &mut visited, s, &mut out);
    }

    let mut scc = vec![0; n + 1];
    let mut num_scc = 1;
    for &s in out.iter().rev() {
        if scc[s] != 0 {
            continue;
        }
        scc[s] = num_scc;
        num_scc += 1;
        dfs2(&adj_t, s, &mut scc);
    }

    // Aggregate coins per SCC and build the condensation DAG.
    // Kosaraju assigns SCC IDs in topological order.
    let mut scc_adj = vec![vec![]; num_scc];
    let mut scc_coins = vec![0; num_scc];
    for (s, l) in adj.iter().enumerate().skip(1) {
        for &t in l {
            if scc[s] != scc[t] {
                scc_adj[scc[s]].push(scc[t]);
            }
        }
        scc_coins[scc[s]] += coins[s];
    }

    // DP over SCC DAG in topological order.
    let mut dp = scc_coins.clone();
    for (s, l) in scc_adj.iter_mut().enumerate().skip(1) {
        l.sort_unstable();
        l.dedup(); // Deduplicate edges.
        for &t in l.iter() {
            dp[t] = max(dp[t], dp[s] + scc_coins[t])
        }
    }
    println!("{}", dp[1..].iter().max().unwrap())
}

fn dfs1(adj: &Vec<Vec<usize>>, visited: &mut Vec<bool>, s: usize, out: &mut Vec<usize>) {
    if visited[s] {
        return;
    }
    visited[s] = true;
    for &t in &adj[s] {
        dfs1(adj, visited, t, out);
    }
    out.push(s);
}

fn dfs2(adj: &Vec<Vec<usize>>, s: usize, scc: &mut Vec<usize>) {
    for &t in &adj[s] {
        if scc[t] == 0 {
            scc[t] = scc[s];
            dfs2(adj, t, scc);
        }
    }
}
