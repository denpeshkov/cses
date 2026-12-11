//! https://cses.fi/problemset/task/1202

use std::{
    cmp::{max, min, Reverse},
    collections::BinaryHeap,
    io::{stdin, Read},
};

fn main() {
    const MOD: usize = 1000000007;

    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m) = (parse(), parse());
    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        adj[s].push((t, w));
    }

    // We use the same idea as in alternative solution below, but optimize it.
    // We run Dijkstra's algorithm while computing DP over the implicit shortest-paths DAG.
    // Since edge weights are positive, popping nodes by increasing distance processes
    // the shortest-paths DAG in topological order, allowing on-the-fly DP transitions.

    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0, 1))); // (distance, node);

    // DP.
    let mut dist = vec![usize::MAX; n + 1];
    dist[1] = 0;
    let mut ways = vec![0; n + 1];
    ways[1] = 1;
    let mut min_f = vec![usize::MAX; n + 1];
    min_f[1] = 0;
    let mut max_f = vec![0; n + 1];
    max_f[1] = 0;

    while let Some(Reverse((d, cur))) = pq.pop() {
        if dist[cur] < d {
            continue;
        }
        for &(t, w) in &adj[cur] {
            if d + w < dist[t] {
                // Found a strictly shorter path: reset DP states for `t`.
                dist[t] = d + w;
                ways[t] = ways[cur];
                min_f[t] = min_f[cur] + 1;
                max_f[t] = max_f[cur] + 1;

                pq.push(Reverse((d + w, t)));
            } else if d + w == dist[t] {
                // Edge belongs to the shortest-paths DAG: accumulate DP transitions.
                ways[t] = (ways[t] + ways[cur]) % MOD;
                min_f[t] = min(min_f[t], min_f[cur] + 1);
                max_f[t] = max(max_f[t], max_f[cur] + 1);
            }
        }
    }
    println!("{} {} {} {}", dist[n], ways[n], min_f[n], max_f[n])
}

/*
// ALternative solution:

fn main() {
    const MOD: usize = 1000000007;

    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m) = (parse(), parse());
    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        adj[s].push((t, w));
    }

    // Idea:
    // 1. Run Dijkstra from node `1` to find the shortest distance to every node.
    // 2. Build the shortest-paths DAG using only edges (u -> v) where dist[u] + w == dist[v].
    // 3. Topologically sort the DAG.
    // 4. Run DP over the DAG to compute:
    //    - number of shortest paths (`ways`)
    //    - minimum flights on a shortest path (`min_f`)
    //    - maximum flights on a shortest path (`max_f`)

    // 1. Run Djikstra.
    let mut pq = BinaryHeap::new();
    pq.push(Reverse((0, 1))); // (distance, node);
    let mut dist = vec![usize::MAX; n + 1];
    dist[1] = 0;
    while let Some(Reverse((d, cur))) = pq.pop() {
        if dist[cur] < d {
            continue;
        }
        for &(t, w) in &adj[cur] {
            if d + w < dist[t] {
                dist[t] = d + w;
                pq.push(Reverse((d + w, t)));
            }
        }
    }

    // 2. Build shortest-paths DAG.
    let mut dag_sp = vec![vec![]; n + 1];
    for s in 1..=n {
        if dist[s] == usize::MAX {
            continue; // Skip unreacahble nodes.
        }
        for &(t, w) in &adj[s] {
            if dist[s] + w == dist[t] {
                dag_sp[s].push(t);
            }
        }
    }

    // 3. Topologically sort the DAG.
    let mut topo = Vec::with_capacity(n);
    let mut visited = vec![false; n + 1];
    visited[1] = true;
    topo_sort(&dag_sp, &mut visited, &mut topo, 1);

    // 4. Run DP over the DAG.
    let mut ways = vec![0; n + 1];
    ways[1] = 1;
    let mut min_f = vec![usize::MAX; n + 1];
    min_f[1] = 0;
    let mut max_f = vec![0; n + 1];
    for &s in topo.iter().rev() {
        for &t in &dag_sp[s] {
            ways[t] = (ways[t] + ways[s]) % MOD;
            min_f[t] = min(min_f[t], min_f[s] + 1);
            max_f[t] = max(max_f[t], max_f[s] + 1);
        }
    }
    println!("{} {} {} {}", dist[n], ways[n], min_f[n], max_f[n])
}

fn topo_sort(adj: &Vec<Vec<usize>>, visited: &mut Vec<bool>, topo: &mut Vec<usize>, cur: usize) {
    for &t in &adj[cur] {
        if !visited[t] {
            visited[t] = true;
            topo_sort(adj, visited, topo, t);
        }
    }
    topo.push(cur);
}
*/
