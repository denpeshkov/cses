//! https://cses.fi/problemset/task/1642

use std::{
    collections::HashMap,
    io::{stdin, Read},
};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    let mut toks = input.split_whitespace();
    let mut parse = || toks.next().unwrap().parse::<isize>().unwrap();

    let (n, target) = (parse() as usize, parse());
    let mut nums = Vec::with_capacity(n);
    for _ in 0..n {
        nums.push(parse());
    }

    let mut sums = HashMap::with_capacity(n);
    for i in 0..n - 1 {
        for j in i + 1..n {
            let sum = nums[i] + nums[j];
            if let Some((li, lj)) = sums.get(&(target - sum)) {
                println!("{} {} {} {}", li + 1, lj + 1, i + 1, j + 1,);
                return;
            }
        }
        for j in 0..i {
            sums.insert(nums[i] + nums[j], (i, j));
        }
    }
    println!("IMPOSSIBLE");
}
