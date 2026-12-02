//! https://cses.fi/problemset/task/1675

use std::{
    io::{stdin, Read},
    mem,
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m) = (parse(), parse());
    let mut edges = Vec::with_capacity(m);
    for _ in 0..m {
        let (e, w) = ((parse(), parse()), parse());
        edges.push((e, w));
    }
    edges.sort_unstable_by_key(|ew| ew.1);

    let mut uf = UF::new(n);
    let mut cost = 0;
    for (e, w) in edges {
        if uf.find(e.0) != uf.find(e.1) {
            uf.union(e.0, e.1);
            cost += w;
        }
    }
    let c = uf.find(1);
    if uf.sizes[c] != n {
        println!("IMPOSSIBLE");
        return;
    }
    println!("{cost}");
}

struct UF {
    links: Vec<usize>,
    sizes: Vec<usize>,
}

impl UF {
    fn new(n: usize) -> Self {
        Self {
            links: (0..=n).collect(),
            sizes: vec![1; n + 1],
        }
    }

    fn union(&mut self, a: usize, b: usize) {
        let (mut ca, mut cb) = (self.find(a), self.find(b));
        if self.sizes[ca] < self.sizes[cb] {
            mem::swap(&mut ca, &mut cb);
        }
        self.links[cb] = ca;
        self.sizes[ca] += self.sizes[cb];
    }

    fn find(&mut self, a: usize) -> usize {
        if self.links[a] == a {
            return a;
        }
        self.links[a] = self.find(self.links[a]);
        self.links[a]
    }
}
