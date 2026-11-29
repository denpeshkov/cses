//! https://cses.fi/problemset/task/2076

use std::{
    cmp::min,
    io::{stdin, Read},
    sync::atomic::{AtomicUsize, Ordering::SeqCst},
};

static TIMER: AtomicUsize = AtomicUsize::new(1);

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
    for _ in 0..m {
        let (s, t) = parse();
        adj[s].push(t);
        adj[t].push(s);
    }

    let mut ts_in = vec![0; n + 1];
    let mut low = vec![usize::MAX; n + 1];
    let mut out = vec![];
    for s in 1..=n {
        if ts_in[s] != 0 {
            continue;
        }
        dfs(&adj, &mut ts_in, &mut low, s, 0, &mut out);
    }
    println!("{}", out.len());
    for e in out {
        println!("{} {}", e.0, e.1);
    }
}

fn dfs(
    adj: &Vec<Vec<usize>>,
    ts_in: &mut Vec<usize>,
    low: &mut Vec<usize>,
    s: usize,
    p: usize,
    out: &mut Vec<(usize, usize)>,
) {
    ts_in[s] = TIMER.fetch_add(1, SeqCst);
    for &t in &adj[s] {
        if t == p {
            // Skip edge to parent.
            continue;
        }
        if ts_in[t] != 0 {
            // Node is already visited - a back edge.
            // Use min of our lowlink and it's discovery time.
            low[s] = min(low[s], ts_in[t]);
        } else {
            // Node is not visited - a new tree edge.
            // Compute lowlink of it's subtree.
            dfs(adj, ts_in, low, t, s, out);
            // Use min of our lowlink and child lowlink.
            low[s] = min(low[s], low[t]);
            // Our discovery time is less than child lowlink,
            // so they can't escape using backlinks - thus edge `s - t` is a bridge.
            if ts_in[s] < low[t] {
                out.push((s, t));
            }
        }
    }
}
