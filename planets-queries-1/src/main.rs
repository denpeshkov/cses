//! https://cses.fi/problemset/task/1750

use std::io::{self, stdin, BufWriter, Read, Write};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, q) = (parse(), parse());

    // Given that k<=10^9, we need to precompute log2(k) ≈ 30 entries for each x.
    let mut succ = vec![vec![0; n + 1]; 30];
    for x in 1..=n {
        succ[0][x] = parse();
    }

    // succ(p, x) = succ(p/2, succ(p/2, x))
    for p in 1..30 {
        for x in 1..=n {
            succ[p][x] = succ[p - 1][succ[p - 1][x]];
        }
    }
    let mut w = BufWriter::new(io::stdout());
    for _ in 0..q {
        let (mut x, k) = (parse(), parse());
        for p in 0..30 {
            if (k & (1 << p)) != 0 {
                x = succ[p][x];
            }
        }
        writeln!(&mut w, "{x}").unwrap();
    }
}
