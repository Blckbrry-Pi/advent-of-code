aoc_tools::aoc_sol!(day01 2026: part1, part2);

fn get_n_sorted<const N: usize, T: Copy>(iter: impl IntoIterator<Item = T>, should_replace: impl Fn(T, T) -> bool) -> [(usize, T); N] {
    let mut iter = iter.into_iter().enumerate();
    let mut chosen = [iter.next().unwrap(); N];
    for (i, count) in iter {
        if !should_replace(chosen[N-1].1, count) { continue }
        chosen[N-1] = (i, count);

        if N < 2 { continue }

        let mut j = N - 2;
        loop {
            if !should_replace(chosen[j].1, count) { break }

            chosen[j+1] = chosen[j];
            chosen[j] = (i, count);

            if j == 0 { break }
            j -= 1;
        }
    }
    chosen
}

pub fn part1(input: &str) -> u64 {
    let ids = parse_input(input);

    let mut counts = [0; 1000];
    for id in ids {
        counts[id as usize] += 1;
    }

    let chosen = get_n_sorted::<3, _>(counts, |existing, new| (new > existing && new != 0) || existing == 0);
    chosen.into_iter().map(|(id, _)| id as u64).product()
}

pub fn part2(input: &str) -> u64 {
    let ids = parse_input(input);

    let mut counts = [0; 1000];
    for id in ids {
        counts[id as usize] += 1;
    }

    let chosen = get_n_sorted::<3, _>(counts, |existing, new| (new < existing && new != 0) || existing == 0);
    chosen.into_iter().map(|(id, _)| id as u64).product()
}

const ID_LEN: usize = 3;

fn parse_n_char_u16<const N: usize>(bytes: &[u8]) -> u16 {
    let mut sum = 0;
    for i in 0..N {
        let mut multiple = 1;
        for _ in i..N-1 {
            multiple *= 10;
        }

        let digit = (bytes[i] - b'0') as u16;
        sum += digit * multiple;
    }
    sum
}

fn parse_input(input: &str) -> impl Iterator<Item = u16> + '_ {
    (0..input.len())
        .step_by(ID_LEN+1)
        .map(|offset| parse_n_char_u16::<ID_LEN>(&input.as_bytes()[offset..offset+ID_LEN+1]))
}
