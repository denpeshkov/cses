//! https://cses.fi/problemset/task/1680

use std::io::{stdin, Read};

fn main() {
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

    // dp[i] - length of the longest path (in vertices) from `1` to `i`.
    let mut dp = vec![1; n + 1];
    let mut parent = vec![0; n + 1];
    for &s in topo.iter().rev() {
        for &t in &adj[s] {
            if dp[t] < dp[s] + 1 {
                dp[t] = dp[s] + 1;
                parent[t] = s;
            }
        }
    }

    if dp[n] == 1 {
        println!("IMPOSSIBLE");
        return;
    }

    let mut path = vec![n];
    let mut cur = parent[n];
    while cur != 0 {
        path.push(cur);
        cur = parent[cur]
    }
    println!("{}", path.len());
    for v in path.iter().rev() {
        print!("{v} ");
    }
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
