aoc_tools::aoc_sol!(day02 2025: part1, part2);

const MAX_ID_DIGITS: usize = 10;

const fn divisor_n(power: u32, mut repeat: u32) -> (u64, u64) {
    let base = 10_u64.pow(power);
    let mut sum = 0;
    while repeat > 0 {
        repeat -= 1;
        sum += base.pow(repeat);
    }
    (sum, base)
}
const fn divisor_array_n<const LEN: usize>(repeat: u32) -> [(u64, u64); LEN] {
    let mut output: [(u64, u64); LEN] = [(0, 0); LEN];
    let mut i = 0;
    while i < LEN as u32 {
        output[i as usize] = divisor_n(i+1, repeat);
        i += 1;
    }
    output
}

const DIVISORS_2: [(u64, u64); MAX_ID_DIGITS / 2] = divisor_array_n(2);
const DIVISORS_3: [(u64, u64); MAX_ID_DIGITS / 3] = divisor_array_n(3);
const DIVISORS_5: [(u64, u64); MAX_ID_DIGITS / 5] = divisor_array_n(5);
const DIVISORS_7: [(u64, u64); MAX_ID_DIGITS / 7] = divisor_array_n(7);

const DIVISORS: &[&[(u64, u64)]] = &[&DIVISORS_2, &DIVISORS_3, &DIVISORS_5, &DIVISORS_7];

pub const fn sum_of_range(from: u64, to: u64) -> u64 {
    let count = to - from + 1;
    let offset = from * count;
    let triangle = count * (count - 1) / 2;
    offset + triangle
}
pub fn sum_for_divisor(divisor: u64, power: u64, start: u64, end: u64) -> u64 {
    let min = divisor * power / 10;
    let max = 10_f32.powi((divisor as f32).log10() as i32) as u64 * power - 1;

    let start = start.max(min);
    let end = end.min(max);

    let start = start.next_multiple_of(divisor);
    let end = end.saturating_sub(divisor - 1).next_multiple_of(divisor); // This is essentially prev_multiple_of
    if start > end { return 0; }

    sum_of_range(start / divisor, end / divisor) * divisor
}
pub fn invalid_id_sum_in_range_p1(start: u64, end: u64) -> u64 {
    let mut sum = 0;
    for &(divisor, power) in &DIVISORS_2 {
        sum += sum_for_divisor(divisor, power, start, end);
    }
    sum
}
pub fn invalid_id_sum_in_range_p2(start: u64, end: u64) -> u64 {
    let mut sum = 0;
    for &(divisor, power) in DIVISORS.iter().copied().flatten() {
        sum += sum_for_divisor(divisor, power, start, end);
    }

    // These are adjustments for 6 & 10 repeat numbers, which are the only
    // numbers <= 10 that are not purely powers of primes

    // This handles numbers that are divisible by 1001 and 10101
    sum -= sum_for_divisor(111111, 10, start, end);
    // This handles numbers that are divisible by 100001 and 101010101
    sum -= sum_for_divisor(1111111111, 10, start, end);
    sum
}

pub fn part1(input: &str) -> u64 {
    let ranges = parse_input(input);
    let mut invalid_id_total = 0;
    for (start, end) in ranges {
        invalid_id_total += invalid_id_sum_in_range_p1(start, end);
    }
    invalid_id_total
}

pub fn part2(input: &str) -> u64 {
    let ranges = parse_input(input);
    let mut invalid_id_total = 0;
    for (start, end) in ranges {
        invalid_id_total += invalid_id_sum_in_range_p2(start, end);
    }
    invalid_id_total
}

fn parse_input(input: &str) -> Vec<(u64, u64)> {
    input.trim()
        .split(',')
        .map(|range| {
            let (start, end) = range.split_once('-').unwrap();
            (start.parse().unwrap(), end.parse().unwrap())
        })
        .collect()
}
