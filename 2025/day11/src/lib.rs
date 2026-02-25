use std::str::FromStr;

aoc_tools::aoc_sol!(day11 2025: part1, part2);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Id(u32);
impl Id {
    const YOU: Self = Self::new(b"you");

    const SVR: Self = Self::new(b"svr");
    const DAC: Self = Self::new(b"dac");
    const FFT: Self = Self::new(b"fft");

    const OUT: Self = Self::new(b"out");

    pub const fn new(s: &[u8]) -> Self {
        let (a, b, c) = (s[0] as u32, s[1] as u32, s[2] as u32);
        Self((a << 16) | (b << 8) | c)
    }
}
impl Debug for Id {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}{}{}", ((self.0 >> 16) & 0xFF) as u8 as char, ((self.0 >> 8) & 0xFF) as u8 as char, (self.0 & 0xFF) as u8 as char)
    }
}
impl FromStr for Id {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.chars().count() != 3 {
            return Err(format!("An ID must be 3 characters, got {}", s.chars().count()));
        } else if s.len() != 3 {
            return Err(format!("An ID must be 3 ASCII characters, received non-ASCII"))
        }
        Ok(Self::new(s.as_bytes()))
    }
}

fn trim_rack_and_count(mut rack: HashMap<Id, Vec<Id>>, allowed_starts: &[Id]) -> (HashMap<Id, Vec<Id>>, HashMap<Id, u16>) {
    let mut counts;
    loop {
        counts = HashMap::<Id, u16>::new();
        for (&id, outputs) in &rack {
            counts.entry(id).or_default();
            for &output in outputs {
                *counts.entry(output).or_default() += 1;
            }
        }
        let mut all_good = true;
        for (id, &count) in &counts {
            if count == 0 && !allowed_starts.contains(id) {
                rack.remove(id);
                all_good = false;
            }
        }
        if all_good { break }
    }
    (rack, counts)
}

pub fn part1(input: &str) -> u64 {
    let rack = parse_input(input);
    let (rack, counts) = trim_rack_and_count(rack, &[Id::YOU]);

    let mut processed = HashMap::<Id, (u16, u64)>::new();
    let mut queue = Vec::<(Id, u64)>::new();
    let mut done = HashMap::<Id, u64>::new();
    queue.push((Id::YOU, 1));
    while let Some((id, count)) = queue.pop() {
        for &output_id in rack.get(&id).unwrap_or(&vec![]) {
            let (updates, curr_count) = processed.entry(output_id).or_insert((0, 0));
            *updates += 1;
            *curr_count += count;

            if *updates < *counts.get(&output_id).unwrap() { continue }
            let queue_val = (output_id, *curr_count);
            processed.remove(&output_id);
            queue.push(queue_val);
        }
        done.insert(id, count);
    }
    *done.get(&Id::OUT).unwrap()
}

pub fn part2(input: &str) -> u64 {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    struct Counts { none: u64, dac: u64, fft: u64, dac_fft: u64 }

    let rack = parse_input(input);
    let (rack, counts) = trim_rack_and_count(rack, &[Id::SVR]);

    let mut processed = HashMap::<Id, (u16, Counts)>::new();
    let mut queue = Vec::<(Id, Counts)>::new();
    let mut done = HashMap::<Id, Counts>::new();
    queue.push((Id::SVR, Counts { none: 1, ..Default::default() }));

    while let Some((id, count)) = queue.pop() {
        for &output_id in rack.get(&id).unwrap_or(&vec![]) {
            let (updates, curr_count) = processed.entry(output_id).or_insert((0, Default::default()));
            *updates += 1;
            if id == Id::DAC {
                curr_count.dac += count.none;
                curr_count.dac += count.dac;

                curr_count.dac_fft += count.fft;
                curr_count.dac_fft += count.dac_fft;
            } else if id == Id::FFT {
                curr_count.fft += count.none;
                curr_count.fft += count.fft;

                curr_count.dac_fft += count.dac;
                curr_count.dac_fft += count.dac_fft;

            } else {
                curr_count.none += count.none;
                curr_count.dac += count.dac;
                curr_count.fft += count.fft;
                curr_count.dac_fft += count.dac_fft;
            }
            // *curr_count += count;

            if *updates < *counts.get(&output_id).unwrap() { continue }
            let queue_val = (output_id, *curr_count);
            processed.remove(&output_id);
            queue.push(queue_val);
        }
        done.insert(id, count);
    }

    done.get(&Id::OUT).unwrap().dac_fft
}

fn parse_input(input: &str) -> HashMap<Id, Vec<Id>> {
    input.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (id, outputs) = l.split_once(": ").unwrap();
            let id = Id::from_str(id).unwrap();
            let outputs: Vec<_> = outputs.split(' ').map(|id| Id::from_str(id).unwrap()).collect();
            (id, outputs)
        })
        .collect()
}
