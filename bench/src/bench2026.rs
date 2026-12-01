use criterion::criterion_main;

// aoc_tools::arena!(arena);

aoc_tools::multi_day_bench!(
    bench_2026 2026:
        day01 (day01_2026), /*day02 (day02_2026), day03 (day03_2026), day04 (day04_2026),
        day05 (day05_2026), day06 (day06_2026), day07 (day07_2026), day08 (day08_2026),
        day09 (day09_2026), day10 (day10_2026), day11 (day11_2026), day12 (day12_2026), */
);

criterion_main!(bench_2026::bench_2026);
