//! https://cses.fi/problemset/task/1681

use std::io::{stdin, Read};

fn main() {
    const MOD: usize = 1000000007;

    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m) = (parse(), parse());
    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t) = (parse(), parse());
        adj[s].push(t);
    }

    let mut topo = Vec::with_capacity(n);
    let mut visited = vec![false; n + 1];
    topo_sort(&adj, &mut topo, &mut visited, 1);

    let mut dp = vec![0; n + 1];
    dp[1] = 1;
    for &s in topo.iter().rev() {
        for &t in &adj[s] {
            dp[t] = (dp[t] + dp[s]) % MOD;
        }
    }
    println!("{}", dp[n]);
}

fn topo_sort(adj: &Vec<Vec<usize>>, topo: &mut Vec<usize>, visited: &mut Vec<bool>, cur: usize) {
    for &t in &adj[cur] {
        if !visited[t] {
            visited[t] = true;
            topo_sort(adj, topo, visited, t);
        }
    }
    topo.push(cur);
}
