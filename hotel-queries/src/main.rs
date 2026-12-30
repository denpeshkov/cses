//! https://cses.fi/problemset/task/1143

use std::{
    cmp::max,
    io::{stdin, Read},
    ops::Range,
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || -> usize { toks.next().unwrap().parse().unwrap() };

    let (n, m) = (parse(), parse());
    let rooms: Vec<_> = (0..n).map(|_| parse()).collect();

    let mut segtree = SegmentTree::new(n);
    segtree.build(&rooms, 1, 0..n);

    for _ in 0..m {
        let req_rooms = parse();
        let ceil_idx = segtree.search(1, 0..n, req_rooms);
        if ceil_idx == n {
            print!("0 ");
            continue;
        }
        print!("{} ", ceil_idx + 1);
        segtree.decrement(1, 0..n, ceil_idx, req_rooms);
    }
}

struct SegmentTree {
    tree: Vec<usize>,
}

impl SegmentTree {
    fn new(len: usize) -> Self {
        Self {
            tree: vec![usize::MIN; len.next_power_of_two() * 2],
        }
    }

    fn build(&mut self, data: &[usize], node: usize, seg: Range<usize>) {
        if seg.len() == 1 {
            self.tree[node] = data[seg.start];
            return;
        }
        let mid = (seg.start + seg.end) / 2;
        self.build(data, 2 * node, seg.start..mid);
        self.build(data, 2 * node + 1, mid..seg.end);
        self.tree[node] = max(self.tree[2 * node], self.tree[2 * node + 1]);
    }

    fn decrement(&mut self, node: usize, seg: Range<usize>, idx: usize, diff: usize) {
        if seg.len() == 1 {
            self.tree[node] -= diff;
            return;
        }
        let mid = (seg.start + seg.end) / 2;
        if idx < mid {
            self.decrement(2 * node, seg.start..mid, idx, diff);
        } else {
            self.decrement(2 * node + 1, mid..seg.end, idx, diff);
        }
        self.tree[node] = max(self.tree[2 * node], self.tree[2 * node + 1]);
    }

    fn search(&self, node: usize, seg: Range<usize>, target: usize) -> usize {
        if self.tree[node] < target {
            return seg.end;
        }
        if seg.len() == 1 {
            return seg.start;
        }
        let mid = (seg.start + seg.end) / 2;
        if self.tree[2 * node] >= target {
            self.search(2 * node, seg.start..mid, target)
        } else {
            self.search(2 * node + 1, mid..seg.end, target)
        }
    }
}
