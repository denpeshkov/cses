//! https://cses.fi/problemset/task/1678

use std::io::{stdin, Read};

use crate::State::*;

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

    let mut parent = vec![0; n + 1];
    let mut state = vec![Unprocessed; n + 1];
    for s in 1..=n {
        if let Some((start, mut end)) = dfs(&adj, &mut parent, &mut state, s) {
            let mut cycle = vec![start];
            while end != start {
                cycle.push(end);
                end = parent[end];
            }
            cycle.push(start);
            println!("{}", cycle.len());
            for v in cycle.iter().rev() {
                print!("{v} ");
            }
            return;
        }
    }
    println!("IMPOSSIBLE");
}

/// dfs returns the cycle's (start, end) nodes, if any.
fn dfs(
    adj: &Vec<Vec<usize>>,
    parent: &mut Vec<usize>,
    state: &mut Vec<State>,
    cur: usize,
) -> Option<(usize, usize)> {
    state[cur] = Processing;
    for &t in &adj[cur] {
        let cycle = match state[t] {
            Unprocessed => {
                parent[t] = cur;
                dfs(adj, parent, state, t)
            }
            Processing => Some((t, cur)), // Found cycle.
            Processed => continue,
        };
        if let Some(cycle) = cycle {
            return Some(cycle);
        };
    }
    state[cur] = Processed;
    None
}

#[derive(Debug, Clone, Copy)]
enum State {
    Unprocessed,
    Processing,
    Processed,
}
