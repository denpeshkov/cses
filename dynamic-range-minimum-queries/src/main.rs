//! https://cses.fi/problemset/task/1649

use std::{
    cmp::min,
    io::{stdin, Read},
    ops::Range,
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse().unwrap();

    let (n, q) = (parse(), parse());

    let mut data = vec![0; n];
    for i in 0..n {
        data[i] = parse();
    }

    let mut st = SegmentTree::new(n);
    st.build(&data, 0, 0..n);
    for _ in 0..q {
        let op = parse();
        if op == 1 {
            let (idx, val) = (parse() - 1, parse());
            st.update(0, 0..n, idx, val);
        } else if op == 2 {
            let (l, r) = (parse() - 1, parse() - 1);
            println!("{}", st.query(0, 0..n, l..r + 1));
        }
    }
}

struct SegmentTree {
    tree: Vec<usize>,
}

impl SegmentTree {
    fn new(len: usize) -> Self {
        Self {
            tree: vec![usize::MAX; len.next_power_of_two() * 2],
        }
    }

    fn build(&mut self, data: &[usize], node: usize, seg: Range<usize>) {
        if seg.len() == 1 {
            self.tree[node] = data[seg.start];
            return;
        }
        let m = (seg.start + seg.end) / 2;
        self.build(data, 2 * node + 1, seg.start..m);
        self.build(data, 2 * node + 2, m..seg.end);
        self.tree[node] = min(self.tree[2 * node + 1], self.tree[2 * node + 2]);
    }

    fn update(&mut self, node: usize, seg: Range<usize>, idx: usize, val: usize) {
        if seg.len() == 1 {
            self.tree[node] = val;
            return;
        }
        let m = (seg.start + seg.end) / 2;
        if idx < m {
            self.update(2 * node + 1, seg.start..m, idx, val)
        } else {
            self.update(2 * node + 2, m..seg.end, idx, val)
        }
        self.tree[node] = min(self.tree[2 * node + 1], self.tree[2 * node + 2]);
    }

    fn query(&mut self, node: usize, seg: Range<usize>, range: Range<usize>) -> usize {
        if seg.end <= range.start || seg.start >= range.end {
            return usize::MAX;
        }
        if range.start <= seg.start && seg.end <= range.end {
            return self.tree[node];
        }
        let m = (seg.start + seg.end) / 2;
        min(
            self.query(2 * node + 1, seg.start..m, range.clone()),
            self.query(2 * node + 2, m..seg.end, range.clone()),
        )
    }
}
