use advent_2026::days::{Day, DayEntry};
use criterion::{Criterion, criterion_group, criterion_main};
use std::fs;
use std::hint::black_box;
use std::time::{Duration, Instant};

struct SummaryRow {
    label: String,
    answer: String,
    average_duration: Duration,
}

fn format_duration(duration: Duration) -> String {
    let nanoseconds = duration.as_nanos();
    if nanoseconds < 1_000 {
        format!("{nanoseconds} ns")
    } else if nanoseconds < 1_000_000 {
        let microseconds = duration.as_secs_f64() * 1_000_000.0;
        format!("{microseconds:.2} µs")
    } else if nanoseconds < 1_000_000_000 {
        let milliseconds = duration.as_secs_f64() * 1_000.0;
        format!("{milliseconds:.2} ms")
    } else {
        let seconds = duration.as_secs_f64();
        format!("{seconds:.2} s")
    }
}

fn bench_part<F>(
    criterion: &mut Criterion,
    benchmark_name: &str,
    label: String,
    answer: String,
    mut run_part: F,
) -> SummaryRow
where
    F: FnMut() -> String,
{
    let mut total_duration = Duration::ZERO;
    let mut iteration_count: u64 = 0;

    criterion.bench_function(benchmark_name, |bencher| {
        bencher.iter(|| {
            let start = Instant::now();
            let output = run_part();
            total_duration += start.elapsed();
            iteration_count += 1;
            output
        })
    });

    let average_duration = if iteration_count > 0 {
        total_duration / (iteration_count as u32)
    } else {
        Duration::ZERO
    };

    SummaryRow {
        label,
        answer,
        average_duration,
    }
}

fn bench_days(criterion: &mut Criterion) {
    let mut entries: Vec<&DayEntry> = inventory::iter::<DayEntry>.into_iter().collect();
    entries.sort_by_key(|entry| entry.day);

    let mut summary_rows: Vec<SummaryRow> = Vec::new();

    for entry in entries {
        let input_path = format!("inputs/day{:02}.txt", entry.day);
        let Ok(input_text) = fs::read_to_string(&input_path) else {
            continue;
        };

        let solver: Box<dyn Day> = (entry.make)();
        let part1_answer = solver.part1(&input_text);
        let part2_answer = solver.part2(&input_text);

        summary_rows.push(bench_part(
            criterion,
            &format!("day{:02}_part1", entry.day),
            format!("Day {:02} Part 1", entry.day),
            part1_answer,
            || solver.part1(black_box(input_text.as_str())),
        ));

        summary_rows.push(bench_part(
            criterion,
            &format!("day{:02}_part2", entry.day),
            format!("Day {:02} Part 2", entry.day),
            part2_answer,
            || solver.part2(black_box(input_text.as_str())),
        ));
    }

    if !summary_rows.is_empty() {
        println!("\n=== Summary ===");
        for row in summary_rows {
            println!(
                "{:<14} | answer: {:<10} | {:>9}",
                row.label,
                row.answer,
                format_duration(row.average_duration)
            );
        }
    }
}

fn custom_criterion() -> Criterion {
    Criterion::default()
        .sample_size(50)
        .warm_up_time(Duration::from_secs(2))
        .measurement_time(Duration::from_secs(8))
}

criterion_group! {
    name = benches;
    config = custom_criterion();
    targets = bench_days
}
criterion_main!(benches);