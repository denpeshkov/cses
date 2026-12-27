//! https://cses.fi/problemset/task/1651

use std::{
    io::{stdin, Read},
    ops::Range,
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || -> usize { toks.next().unwrap().parse::<usize>().unwrap() };

    let (n, q) = (parse(), parse());
    let mut diff = vec![0isize; n];
    let mut prev = 0isize;
    for i in 0..n {
        let num = parse() as isize;
        diff[i] = num - prev;
        prev = num;
    }

    let mut st = SegmentTree::new(n);
    st.build(&diff, 1, 0..n);

    for _ in 0..q {
        let op = parse();
        if op == 1 {
            let (l, r, incr) = (parse() - 1, parse() - 1, parse());
            st.update(1, 0..n, l, incr as isize);
            if r + 1 < n {
                st.update(1, 0..n, r + 1, -(incr as isize));
            }
        } else if op == 2 {
            let idx = parse() - 1;
            println!("{}", st.query(1, 0..n, 0..idx + 1));
        }
    }
}

struct SegmentTree {
    tree: Vec<isize>,
}

impl SegmentTree {
    fn new(len: usize) -> Self {
        Self {
            tree: vec![0; len.next_power_of_two() * 2],
        }
    }

    fn build(&mut self, data: &[isize], node: usize, seg: Range<usize>) {
        if seg.len() == 1 {
            self.tree[node] = data[seg.start];
            return;
        }
        let m = (seg.start + seg.end) / 2;
        self.build(data, 2 * node, seg.start..m);
        self.build(data, 2 * node + 1, m..seg.end);
        self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
    }

    fn update(&mut self, node: usize, seg: Range<usize>, idx: usize, val: isize) {
        if seg.len() == 1 {
            self.tree[node] += val; // We increase here.
            return;
        }
        let m = (seg.start + seg.end) / 2;
        if idx < m {
            self.update(2 * node, seg.start..m, idx, val)
        } else {
            self.update(2 * node + 1, m..seg.end, idx, val)
        }
        self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
    }

    fn query(&mut self, node: usize, seg: Range<usize>, range: Range<usize>) -> isize {
        if seg.end <= range.start || seg.start >= range.end {
            return 0;
        }
        if range.start <= seg.start && seg.end <= range.end {
            return self.tree[node];
        }
        let m = (seg.start + seg.end) / 2;
        self.query(2 * node, seg.start..m, range.clone())
            + self.query(2 * node + 1, m..seg.end, range.clone())
    }
}
