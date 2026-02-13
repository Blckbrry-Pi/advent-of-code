use std::str::FromStr;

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
const DIVISORS_4: [(u64, u64); MAX_ID_DIGITS / 4] = divisor_array_n(4);
const DIVISORS_5: [(u64, u64); MAX_ID_DIGITS / 5] = divisor_array_n(5);
const DIVISORS_X: [(u64, u64); MAX_ID_DIGITS - 5] = [(111111, 10), (1111111, 10), (11111111, 10), (111111111, 10), (1111111111, 10)];

const DIVISORS: &[&[(u64, u64)]] = &[&DIVISORS_2, &DIVISORS_3, &DIVISORS_4, &DIVISORS_5, &DIVISORS_X];

pub fn is_invalid(n: u64) -> bool {
    let mut top = 10;
    while top < n {
        let div = top + 1;
        let quo = n / div;
        if quo + quo * top == n {
            if quo * 10 >= top && quo < top {
                return true;
            }
        }
        top *= 10;
    }
    false
}

pub fn is_invalid_p2(n: u64) -> bool {
    for &(divisor, power) in DIVISORS.iter().copied().flatten() {
        let quo = n / divisor;
        if quo * divisor == n {
            if quo < power && quo * 10 >= power {
                return true;
            }
        }
    }
    false
}

pub fn part1(input: &str) -> u64 {
    let ranges = parse_input(input);
    let mut invalid_id_total = 0;
    for (start, end) in ranges {
        for n in start..=end {
            if is_invalid(n) {
                // println!("{n}");
                invalid_id_total += n;
            }
        }
    }
    invalid_id_total
}

pub fn part2(input: &str) -> u64 {
    let ranges = parse_input(input);
    let mut invalid_id_total = 0;
    for (start, end) in ranges {
        for n in start..=end {
            if is_invalid_p2(n) {
                invalid_id_total += n;
            }
        }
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
