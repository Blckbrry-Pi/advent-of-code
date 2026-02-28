use criterion::criterion_main;

// aoc_tools::arena!(arena);

aoc_tools::multi_day_bench!(
    bench_2025 2025:
        day01 (day01_2025), day02 (day02_2025), day03 (day03_2025), day04 (day04_2025),
        day05 (day05_2025), day06 (day06_2025), day07 (day07_2025), day08 (day08_2025),
        day09 (day09_2025), day10 (day10_2025), day11 (day11_2025), day12 (day12_2025),
);

criterion_main!(bench_2025::bench_2025);
