aoc_tools::aoc_sol!(day01 2025: part1, part2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Turn {
    L(u16),
    R(u16),
}
impl Turn {
    pub fn equivalent_modulo(&self) -> u8 {
        match self {
            Self::L(rot) => 100 - (rot % 100) as u8,
            Self::R(rot) => (rot % 100) as u8,
        }
    }
    pub fn equivalent_signed(&self) -> i16 {
        match *self {
            Self::L(rot) => -(rot as i16),
            Self::R(rot) => rot as i16,
        }
    }
}


pub fn part1(input: &str) -> i64 {
    let turns = parse_input(input);
    let mut curr_pos = 50;
    let mut zeros = 0;
    for turn in turns {
        curr_pos += turn.equivalent_modulo();
        curr_pos %= 100;
        if curr_pos == 0 {
            zeros += 1;
        }
    }
    zeros
}

pub fn part2(input: &str) -> i16 {
    let turns = parse_input(input);
    let mut curr_pos = 50;
    let mut zeros = 0;
    for turn in turns {
        let new_curr_pos = curr_pos + turn.equivalent_signed();
        let new_zero_crosses = new_curr_pos.div_euclid(100).abs();
        let new_curr_pos = new_curr_pos.rem_euclid(100);
        zeros += new_zero_crosses;

        if turn.equivalent_signed() < 0 {
            if curr_pos == 0 { zeros -= 1; }
            if new_curr_pos == 0 { zeros += 1; }
        }

        curr_pos = new_curr_pos;
        println!("{zeros}, {curr_pos}");
    }
    zeros
}

fn parse_input(input: &str) -> Vec<Turn> {
    input.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (dir, turn) = l.split_at(1);
            let turn = turn.parse().unwrap();
            if dir == "L" {
                Turn::L(turn)
            } else if dir == "R" {
                Turn::R(turn)
            } else { unreachable!() }
        })
        .collect()
}
