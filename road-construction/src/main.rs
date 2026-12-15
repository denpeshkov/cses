//! https://cses.fi/problemset/task/1676

use std::{
    cmp::max,
    io::{stdin, stdout, BufWriter, Read, Write},
    mem,
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, m) = (parse(), parse());

    let mut w = BufWriter::new(stdout());
    let mut uf = UF::new(n);
    for _ in 0..m {
        let (a, b) = (parse(), parse());
        uf.union(a, b);
        writeln!(&mut w, "{} {}", uf.components, uf.largest_component).unwrap();
    }
}

#[derive(Debug)]
struct UF {
    links: Vec<usize>,
    sizes: Vec<usize>,
    components: usize,
    largest_component: usize,
}

impl UF {
    fn new(n: usize) -> Self {
        Self {
            links: (0..=n).collect(),
            sizes: vec![1; n + 1],
            components: n,
            largest_component: 1,
        }
    }

    fn union(&mut self, a: usize, b: usize) {
        let (mut a, mut b) = (self.find(a), self.find(b));
        if a == b {
            return;
        }
        if self.sizes[a] < self.sizes[b] {
            mem::swap(&mut a, &mut b);
        }
        self.links[b] = self.links[a];
        self.sizes[a] += self.sizes[b];
        self.largest_component = max(self.largest_component, self.sizes[a]);
        self.components -= 1;
    }

    fn find(&mut self, a: usize) -> usize {
        if self.links[a] == a {
            return a;
        }
        self.links[a] = self.find(self.links[a]);
        self.links[a]
    }
}
