aoc_tools::aoc_sol!(day05 2025: part1, part2);

pub fn combine_ranges(mut ranges: Vec<(u64, u64)>) -> Vec<(u64, u64)> {
    let mut curr_set = HashSet::<(u64, u64)>::new();
    while let Some(to_add) = ranges.pop() {
        let mut offending_range = None;
        for &range in &curr_set {
            let range_min = if range.0 < to_add.0 { range } else { to_add };
            let range_max = if range.0 < to_add.0 { to_add } else { range };
            if range_max.0 > range_min.1 { continue }
            
            offending_range = Some(range);
            ranges.push((range_min.0, range_min.1.max(range_max.1)));
            break;
        }
        if let Some(to_remove) = offending_range {
            curr_set.remove(&to_remove);
        } else {
            curr_set.insert(to_add);
        }
    }
    curr_set.into_iter().collect()
}

pub fn part1(input: &str) -> i64 {
    let (ranges, ids) = parse_input(input);
    let mut count = 0;
    for id in ids {
        for &(start, end) in &ranges {
            if start <= id && id < end {
                count += 1;
                break;
            }
        }
    }
    count
}

pub fn part2(input: &str) -> u64 {
    let (ranges, _) = parse_input(input);
    let ranges = combine_ranges(ranges);
    ranges.into_iter().map(|(start, end)| end - start).sum()
}

fn parse_input(input: &str) -> (Vec<(u64, u64)>, Vec<u64>) {
    let (ranges, ids) = input.split_once("\n\n").unwrap();
    let ranges = ranges.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (start, end) = l.split_once('-').unwrap();
            let start = start.parse().unwrap();
            let end: u64 = end.parse().unwrap();
            (start, end + 1)
        })
        .collect();
    let ids = ids.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| l.parse().unwrap())
        .collect();
    (ranges, ids)
}
