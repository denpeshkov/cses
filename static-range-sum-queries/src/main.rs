//! https://cses.fi/problemset/task/1646

use std::io::{stdin, Read};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, q) = (parse(), parse());
    let mut pref_sum = vec![0; n + 1];
    for i in 1..=n {
        let num = parse();
        pref_sum[i] = pref_sum[i - 1] + num;
    }
    for _ in 0..q {
        let (a, b) = (parse(), parse());
        println!("{}", pref_sum[b] - pref_sum[a - 1]);
    }
}
