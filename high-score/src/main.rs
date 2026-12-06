//! https://cses.fi/problemset/task/1673

use std::{
    cmp::min,
    collections::VecDeque,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse::<isize>().unwrap();

    let (n, m) = (parse() as usize, parse() as usize);

    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse() as usize, parse() as usize, parse());
        // Negate weights to convert longest path into shortest path.
        adj[s].push((t, -w));
    }

    let mut dist = vec![isize::MAX; n + 1];
    dist[1] = 0;

    // Standard Bellman-Ford: relax all edges `n` - 1 times.
    for _ in 0..n - 1 {
        for s in 1..=n {
            // Skip unreachable nodes so only nodes reachable from `1` can relax.
            // This removes the need for a separate reachability check from `1`.
            if dist[s] == isize::MAX {
                continue;
            }
            for &(t, w) in &adj[s] {
                dist[t] = min(dist[t], dist[s].saturating_add(w));
            }
        }
    }

    // Collect all nodes that still relax on the `n`-th iteration (affected by a negative cycle).
    let mut queue = VecDeque::new();
    let mut visited = vec![false; n + 1];
    for s in 1..=n {
        if dist[s] == isize::MAX {
            continue;
        }
        for &(t, w) in &adj[s] {
            if dist[s].saturating_add(w) < dist[t] && !visited[t] {
                visited[t] = true;
                queue.push_back(t);
            }
        }
    }

    // Multi-source BFS to check whether node `n` is reachable from any negative cycle.
    while let Some(s) = queue.pop_front() {
        if s == n {
            println!("-1");
            return;
        }
        for &(t, _) in &adj[s] {
            if !visited[t] {
                visited[t] = true;
                queue.push_back(t);
            }
        }
    }

    // Negate back to restore the maximum score.
    println!("{}", -dist[n]);
}

/*
// Alternative solution: propagate -INF for `n` more iterations instead of running BFS.

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse::<isize>().unwrap();

    let (n, m) = (parse() as usize, parse() as usize);

    let mut edges = Vec::with_capacity(m);
    for _ in 0..m {
        let (s, t, w) = (parse() as usize, parse() as usize, parse());
        // Negate weights to convert longest path into shortest path.
        edges.push((s, t, -w));
    }

    let mut dist = vec![isize::MAX; n + 1];
    dist[1] = 0;

    // Standard Bellman-Ford: relax all edges `n` - 1 times.
    for _ in 0..n - 1 {
        for &(s, t, w) in &edges {
            if dist[s] != isize::MAX {
                dist[t] = min(dist[t], dist[s].saturating_add(w));
            }
        }
    }

    // Run `n` extra iterations to mark nodes affected by a negative cycle with -INF
    // and propagate that state to all reachable nodes.
    for _ in 0..n {
        for &(s, t, w) in &edges {
            if dist[s] == isize::MAX {
                continue;
            }
            if dist[s] == isize::MIN || dist[s].saturating_add(w) < dist[t] {
                dist[t] = isize::MIN;
            }
        }
    }

    if dist[n] == isize::MIN {
        println!("-1");
    } else {
        // Negate back to restore the maximum score.
        println!("{}", -dist[n]);
    }
}
*/
