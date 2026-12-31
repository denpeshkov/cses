//! https://cses.fi/problemset/task/1749

use std::{
    io::{stdin, Read},
    ops::Range,
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || -> usize { toks.next().unwrap().parse().unwrap() };

    let n = parse();
    let nums: Vec<_> = (0..n).map(|_| parse()).collect();

    let mut segtree = SegmentTree::new(n);
    segtree.build(1, 0..n);

    for _ in 0..n {
        let idx = parse();
        let i = segtree.search(1, 0..n, idx);
        segtree.remove(1, 0..n, i);
        print!("{} ", nums[i]);
    }
}

struct SegmentTree {
    tree: Vec<usize>,
}

impl SegmentTree {
    fn new(len: usize) -> Self {
        Self {
            tree: vec![0; len.next_power_of_two() * 2],
        }
    }

    fn build(&mut self, node: usize, seg: Range<usize>) {
        if seg.len() == 1 {
            self.tree[node] = 1;
            return;
        }
        let mid = (seg.start + seg.end) / 2;
        self.build(2 * node, seg.start..mid);
        self.build(2 * node + 1, mid..seg.end);
        self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
    }

    fn remove(&mut self, node: usize, seg: Range<usize>, idx: usize) {
        if seg.len() == 1 {
            self.tree[node] = 0;
            return;
        }
        let mid = (seg.start + seg.end) / 2;
        if idx < mid {
            self.remove(2 * node, seg.start..mid, idx);
        } else {
            self.remove(2 * node + 1, mid..seg.end, idx);
        }
        self.tree[node] = self.tree[2 * node] + self.tree[2 * node + 1];
    }

    fn search(&self, node: usize, seg: Range<usize>, target: usize) -> usize {
        if seg.len() == 1 {
            return seg.start;
        }
        let mid = (seg.start + seg.end) / 2;
        if self.tree[2 * node] >= target {
            self.search(2 * node, seg.start..mid, target)
        } else {
            let target = target - self.tree[2 * node]; // All 1s from the left subtree.
            self.search(2 * node + 1, mid..seg.end, target)
        }
    }
}
