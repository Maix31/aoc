use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;

fn bench_days(c: &mut Criterion) {
    for day in aoc2026::DAYS {
        c.bench_function(&format!("{}_part_1", day.name), |b| {
            b.iter(|| (day.part_1)(black_box(day.input)))
        });
        c.bench_function(&format!("{}_part_2", day.name), |b| {
            b.iter(|| (day.part_2)(black_box(day.input)))
        });
    }
}

criterion_group!(benches, bench_days);
criterion_main!(benches);
