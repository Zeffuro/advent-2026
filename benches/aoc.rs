use advent_2026::days::DayEntry;
use criterion::{Criterion, criterion_group, criterion_main};
use std::fs;
use std::hint::black_box;

fn bench_days(c: &mut Criterion) {
    let mut entries: Vec<&DayEntry> = inventory::iter::<DayEntry>.into_iter().collect();
    entries.sort_by_key(|e| e.day);

    for entry in entries {
        let path = format!("inputs/day{:02}.txt", entry.day);
        let Ok(input) = fs::read_to_string(&path) else {
            continue;
        };

        let solver = (entry.make)();
        println!(
            "Day {:02} | Part 1: {} | Part 2: {}",
            entry.day,
            solver.part1(&input),
            solver.part2(&input)
        );

        let p1_name = format!("day{:02}_part1", entry.day);
        c.bench_function(&p1_name, |b| {
            b.iter(|| solver.part1(black_box(input.as_str())))
        });

        let p2_name = format!("day{:02}_part2", entry.day);
        c.bench_function(&p2_name, |b| {
            b.iter(|| solver.part2(black_box(input.as_str())))
        });
    }
}

criterion_group!(benches, bench_days);
criterion_main!(benches);