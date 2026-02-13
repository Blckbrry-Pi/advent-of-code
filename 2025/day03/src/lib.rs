aoc_tools::aoc_sol!(day03 2025: part1, part2);

pub fn max_idx_val(range: &[u8], front_offset: usize, back_offset: usize) -> (usize, u8) {
    let mut best_idx = 0;
    let mut best_val = 0;
    for i in front_offset..range.len() - back_offset {
        if range[i] > best_val {
            best_idx = i;
            best_val = range[i];
        }
    }
    (best_idx, best_val)
}

pub fn best_n(battery: &[u8], n: usize) -> u64 {
    let mut total = 0;
    let mut front_offset = 0;
    for i in (0..n).rev() {
        let (chosen_idx, val) = max_idx_val(battery, front_offset, i);
        front_offset = chosen_idx + 1;
        total *= 10;
        total += val as u64;
    }
    total
}

pub fn part1(input: &str) -> u64 {
    let batteries = parse_input(input);
    let mut sum = 0;
    for battery in batteries {
        sum += best_n(&battery, 2);
    }
    sum
}

pub fn part2(input: &str) -> u64 {
    let batteries = parse_input(input);
    let mut sum = 0;
    for battery in batteries {
        sum += best_n(&battery, 12);
    }
    sum
}

fn parse_input(input: &str) -> Vec<Vec<u8>> {
    input.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().map(|c| (c as u8) - b'0').collect())
        .collect()
}
