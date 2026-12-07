use advent_of_code_2026::solutions::day_05;
use criterion::{Criterion, criterion_group, criterion_main};

/// Run this benchmark using
/// ```shell
/// $ cargo bench
/// ```
fn day05(c: &mut Criterion) {
    let input = include_str!("../inputs/day_05.txt").trim();
    let mut group = c.benchmark_group("day05");

    group.bench_function("part1", |b| {
        b.iter(|| day_05::solve_1(input));
    });

    group.bench_function("part2", |b| {
        b.iter(|| day_05::solve_2(input));
    });
}

criterion_group!(benches, day05);
criterion_main!(benches);
