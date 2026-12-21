//! https://cses.fi/problemset/task/1647

use std::{
    cmp::min,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || -> usize { toks.next().unwrap().parse().unwrap() };

    let (n, q) = (parse(), parse());

    let logn = n.ilog2() as usize;
    let mut min_tbl = vec![vec![]; logn + 1];
    for _ in 0..n {
        min_tbl[0].push(parse());
    }

    for k in 1..=logn {
        for i in 0..=n - (1 << k) {
            let minv = min(min_tbl[k - 1][i], min_tbl[k - 1][i + (1 << (k - 1))]);
            min_tbl[k].push(minv);
        }
    }

    for _ in 0..q {
        let (a, b) = (parse() - 1, parse() - 1);
        let t = (b - a + 1).ilog2() as usize;
        println!("{}", min(min_tbl[t][a], min_tbl[t][b + 1 - (1 << t)]))
    }
}
