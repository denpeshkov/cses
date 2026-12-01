//! https://cses.fi/problemset/task/1690

use std::io::{stdin, Read};

fn main() {
    const MOD: usize = 1000000007;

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
    for _ in 1..=m {
        let (s, t) = parse();
        adj[s].push(t);
    }

    // dp[S][x] - Number of paths to visit all nodes of S exactly once and end at node x.
    let mut dp = vec![vec![0; n + 1]; 1 << n];
    dp[1][1] = 1;
    // Step by 2 to only visit masks where bit 0 (city 1) is in `set`.
    for set in (1..(1 << n)).step_by(2) {
        for s in 1..=n {
            if dp[set][s] == 0 {
                continue;
            }
            for &t in &adj[s] {
                let tb = 1 << (t - 1);
                if set & tb == 0 {
                    // `t` is not already in the `set`.
                    dp[set | tb][t] = (dp[set | tb][t] + dp[set][s]) % MOD;
                }
            }
        }
    }
    println!("{}", dp[(1 << n) - 1][n]);
}
