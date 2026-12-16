//! https://cses.fi/problemset/task/1684

use std::io::{stdin, Read};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m): (usize, usize) = (parse(), parse());

    let mut adj = vec![vec![]; 2 * (m + 1)];
    let mut adj_t = vec![vec![]; 2 * (m + 1)]; // Transpose.
    for _ in 0..n {
        let c1 = toks.next().unwrap();
        let mut t1: usize = toks.next().unwrap().parse().unwrap();
        let c2 = toks.next().unwrap();
        let mut t2: usize = toks.next().unwrap().parse().unwrap();

        // Even nodes for `t`, odd for `!t`.
        t1 = if c1 == "-" { (t1 * 2) ^ 1 } else { t1 * 2 };
        t2 = if c2 == "-" { (t2 * 2) ^ 1 } else { t2 * 2 };

        adj[t1 ^ 1].push(t2); // (t1 | t2) == (!t1 -> t2)
        adj[t2 ^ 1].push(t1); // (t1 | t2) == (!t2 -> t1)
        adj_t[t2].push(t1 ^ 1);
        adj_t[t1].push(t2 ^ 1);
    }

    let mut visited = vec![false; 2 * (m + 1)];
    let mut out = vec![];
    for s in 2..=2 * m + 1 {
        if !visited[s] {
            // Traverse transposed graph first so largest finishing time = sink SCC in `adj`.
            dfs1(&adj_t, &mut visited, s, &mut out);
        }
    }

    let mut scc = vec![0; 2 * (m + 1)];
    let mut scc_out = vec![];
    let mut c = 0;
    for s in out.into_iter().rev() {
        if scc[s] != 0 {
            continue;
        }
        c += 1;
        scc[s] = c;
        dfs2(&adj, s, &mut scc, &mut scc_out);
    }

    let mut ans = vec![""; m + 1];
    for t in scc_out {
        if scc[t] == scc[t ^ 1] {
            println!("IMPOSSIBLE");
            return;
        }
        if ans[t / 2].is_empty() {
            // Sink SCCs are discovered first, so the first literal of a variable
            // we see in `scc_out` is the one that must be assigned `true`.
            ans[t / 2] = if t & 1 == 0 { "+" } else { "-" };
        }
    }

    for &a in &ans[1..] {
        print!("{a} ");
    }
}

fn dfs1(adj: &[Vec<usize>], visited: &mut [bool], s: usize, out: &mut Vec<usize>) {
    visited[s] = true;
    for &t in &adj[s] {
        if !visited[t] {
            dfs1(adj, visited, t, out);
        }
    }
    out.push(s);
}

fn dfs2(adj: &[Vec<usize>], s: usize, scc: &mut [usize], out: &mut Vec<usize>) {
    out.push(s);
    for &t in &adj[s] {
        if scc[t] == 0 {
            scc[t] = scc[s];
            dfs2(adj, t, scc, out);
        }
    }
}
