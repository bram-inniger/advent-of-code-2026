#![allow(dead_code)]

pub mod a_star;
pub mod circular_list;
pub mod union_find;

pub const BASE_10: u32 = 10;

pub const fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

pub const fn gcd(a: u64, b: u64) -> u64 {
    let mut pair = (a, b);

    while pair.1 > 0 {
        pair = (pair.1, pair.0 % pair.1);
    }

    pair.0
}

// Integer sqrt based on Newton's method
pub const fn isqrt(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }

    let mut x = n;
    let mut y = x.div_ceil(2);

    while y < x {
        x = y;
        y = u64::midpoint(x, n / x);
    }

    x
}

#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash, Default)]
pub struct Coordinate {
    pub x: i32,
    pub y: i32,
}
