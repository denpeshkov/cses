//! https://cses.fi/problemset/task/1672

use std::{
    cmp::min,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m, q) = (parse(), parse(), parse());

    let mut dist = vec![vec![usize::MAX; n + 1]; n + 1];
    for i in 1..=n {
        dist[i][i] = 0;
    }
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        dist[s][t] = min(dist[s][t], w);
        dist[t][s] = min(dist[t][s], w);
    }

    for k in 1..=n {
        for s in 1..=n {
            for t in 1..=n {
                dist[s][t] = min(dist[s][t], dist[s][k].saturating_add(dist[k][t]));
            }
        }
    }

    for _ in 0..q {
        let (s, t) = (parse(), parse());
        println!(
            "{}",
            if dist[s][t] == usize::MAX {
                -1
            } else {
                dist[s][t] as isize
            },
        )
    }
}
