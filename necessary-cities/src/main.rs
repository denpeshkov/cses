//! https://cses.fi/problemset/task/2077

use std::{
    cmp::min,
    io::{stdin, Read},
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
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
    let mut cut_vertx = vec![];

    for s in 1..=n {
        if ts_in[s] != 0 {
            continue;
        }
        dfs(&adj, &mut ts_in, &mut low, s, 0, &mut cut_vertx);
    }
    println!("{}", cut_vertx.len());
    for v in cut_vertx {
        print!("{v} ");
    }
}

fn dfs(
    adj: &Vec<Vec<usize>>,
    ts_in: &mut Vec<usize>,
    low: &mut Vec<usize>,
    s: usize,
    p: usize,
    out: &mut Vec<usize>,
) {
    ts_in[s] = TIMER.fetch_add(1, Relaxed);
    let mut children_cnt = 0;
    let mut is_cut = false;
    for &t in &adj[s] {
        if t == p {
            continue;
        }
        if ts_in[t] != 0 {
            low[s] = min(low[s], ts_in[t]);
        } else {
            children_cnt += 1;
            dfs(adj, ts_in, low, t, s, out);
            low[s] = min(low[s], low[t]);
            if ts_in[s] <= low[t] && p != 0 {
                is_cut = true;
            }
        }
    }
    if is_cut || (p == 0 && children_cnt > 1) {
        out.push(s);
    }
}
