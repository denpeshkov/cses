//! https://cses.fi/problemset/task/1195

use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse::<usize>().unwrap();

    let (n, m) = (parse(), parse());

    let mut adj = vec![vec![]; n + 1];
    for _ in 0..m {
        let (s, t, w) = (parse(), parse(), parse());
        adj[s].push((t, w));
    }

    // dist[u].0 = min cost to `u` without coupon.
    // dist[u].1 = min cost to `u` with coupon.
    let mut dist = vec![(usize::MAX, usize::MAX); n + 1];
    let mut pq = BinaryHeap::new();
    dist[1] = (0, 0);
    pq.push(Reverse((0, 1, false))); // cost, vertex, if coupon is used
    pq.push(Reverse((0, 1, true))); // cost, vertex, if coupon is used

    while let Some(Reverse((d, s, used))) = pq.pop() {
        if (used && d > dist[s].1) || (!used && d > dist[s].0) {
            continue;
        }
        if s == n {
            break;
        }
        for &(t, w) in &adj[s] {
            if used {
                // Add weight without coupon to distance with coupon.
                if d + w < dist[t].1 {
                    dist[t].1 = d + w;
                    pq.push(Reverse((d + w, t, true)));
                }
            } else {
                // Add weight without coupon to distance without coupon.
                if d + w < dist[t].0 {
                    dist[t].0 = d + w;
                    pq.push(Reverse((d + w, t, false)));
                }
                // Add weight with coupon to distance without coupon.
                if d + w / 2 < dist[t].1 {
                    dist[t].1 = d + w / 2;
                    pq.push(Reverse((d + w / 2, t, true)));
                }
            }
        }
    }
    println!("{}", dist[n].1);
}
