use advent_of_code_2026::solutions::*;
use criterion::{Criterion, criterion_group, criterion_main};

/// Run this benchmark using
/// ```shell
/// $ cargo bench
/// ```
fn day04(c: &mut Criterion) {
    let input = include_str!("../inputs/day_04.txt").trim();
    let mut group = c.benchmark_group("day04");

    group.bench_function("part1", |b| {
        b.iter(|| day_04::solve_1(input));
    });

    group.bench_function("part2", |b| {
        b.iter(|| day_04::solve_2(input));
    });
}

criterion_group!(benches, day04);
criterion_main!(benches);
