use std::io::{stdin, Read};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();

    let (n, q) = (
        toks.next().unwrap().parse().unwrap(),
        toks.next().unwrap().parse().unwrap(),
    );
    let mut pref = vec![vec![0; n + 1]; n + 1];

    for i in 0..n {
        for (j, b) in toks.next().unwrap().bytes().enumerate() {
            let v = if b == b'*' { 1 } else { 0 };
            pref[i + 1][j + 1] = pref[i + 1][j] + pref[i][j + 1] - pref[i][j] + v;
        }
    }

    for _ in 0..q {
        let (r1, c1, r2, c2) = (
            toks.next().unwrap().parse::<usize>().unwrap(),
            toks.next().unwrap().parse::<usize>().unwrap(),
            toks.next().unwrap().parse::<usize>().unwrap(),
            toks.next().unwrap().parse::<usize>().unwrap(),
        );

        println!(
            "{}",
            pref[r2][c2] - pref[r2][c1 - 1] - pref[r1 - 1][c2] + pref[r1 - 1][c1 - 1]
        );
    }
}
