aoc_tools::aoc_sol!(day06 2025: part1, part2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op { Add, Mul }
impl Op {
    pub fn apply(&self, numbers: impl Iterator<Item = u64>) -> u64 {
        let mut curr = match self {
            Self::Add => 0,
            Self::Mul => 1,
        };
        for number in numbers {
            match self {
                Self::Add => curr += number,
                Self::Mul => curr *= number,
            }
        }
        curr
    }
}

pub fn to_numbers_p1<'a>(lines: &'a [&'a str]) -> impl Iterator<Item = u64> + 'a {
    lines.iter().map(|l| l.trim_ascii().parse().unwrap())
}
pub fn to_numbers_p2<'a>(lines: &'a [&'a str]) -> impl Iterator<Item = u64> + 'a {
    (0..lines[0].len()).map(move |i| {
        let mut total = 0;
        for line in lines {
            let c = line.as_bytes()[i];
            if c == b' ' { continue }
            total *= 10;
            total += (c - b'0') as u64;
        }
        total
    })
}

pub fn part1(input: &str) -> u64 {
    let problems = parse_input(input);
    let mut grand_total = 0;
    for (lines, op) in problems {
        grand_total += op.apply(to_numbers_p1(&lines));
    }
    grand_total
}

pub fn part2(input: &str) -> u64 {
    let problems = parse_input(input);
    let mut grand_total = 0;
    for (lines, op) in problems {
        grand_total += op.apply(to_numbers_p2(&lines));
    }
    grand_total
}

fn parse_input(input: &str) -> Vec<(Vec<&str>, Op)> {
    let (num_lines, op_line) = input.trim_end_matches('\n').rsplit_once('\n').unwrap();
    let num_lines: Vec<_> = num_lines.lines().collect();

    let mut offset = op_line.len();
    let mut problems = vec![];
    loop {
        let end = offset;
        while op_line.as_bytes().get(offset).is_none_or(|&v| v == b' ') {
            offset -= 1;
        }

        let mut numbers = Vec::with_capacity(num_lines.len());
        for line in &num_lines {
            numbers.push(&line[offset..end]);
        }
        let op = match op_line.as_bytes()[offset] {
            b'+' => Op::Add,
            b'*' => Op::Mul,
            _ => unreachable!(),
        };
        problems.push((numbers, op));

        if offset == 0 { break }
        else { offset -= 1; }
    }
    problems
}
