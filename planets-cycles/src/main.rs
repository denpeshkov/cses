//! https://cses.fi/problemset/task/1751

use std::{
    io::{stdin, Read},
    vec,
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let n = parse();
    let mut dest = vec![0; n + 1];
    for x in 1..=n {
        dest[x] = parse();
    }

    let mut dist = vec![0; n + 1];
    let mut path = Vec::with_capacity(n);
    let mut depth = vec![0; n + 1];
    for start in 1..=n {
        if dist[start] != 0 {
            continue;
        }

        path.clear();
        let mut x = start;
        while depth[x] == 0 && dist[x] == 0 {
            path.push(x);
            depth[x] = path.len();
            x = dest[x];
        }

        if dist[x] == 0 {
            // Found a new cycle.

            let dx = depth[x];
            depth[x] = 0;
            let mut d = path.len() - dx + 1;
            // Assign distance to nodes on the path.
            while let Some(v) = path.pop() {
                if path.len() + 1 < dx {
                    d += 1; // Increment distance for nodes leading into the cycle.
                }
                dist[v] = d;
                depth[v] = 0;
            }
        } else {
            // Merge with existing cycle.

            // Assign distance to nodes on the path.
            let mut d = dist[x] + 1;
            while let Some(v) = path.pop() {
                dist[v] = d;
                depth[v] = 0;
                d += 1;
            }
        }
    }
    for d in &dist[1..] {
        print!("{d} ");
    }
}
