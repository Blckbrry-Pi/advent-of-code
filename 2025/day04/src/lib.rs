use std::str::FromStr;


aoc_tools::aoc_sol!(day04 2025: part1, part2);
aoc_tools::map_struct!(Map of Cell, pos Scalar; +y => D);

impl Map {
    pub fn update_cell(&mut self, pos: Pos) {
        if !self.get_raw(pos).unwrap().has_roll { return; }

        let mut count_adjacent = 0;
        'outer: {
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let test_pos = Pos { x: pos.x + dx, y: pos.y + dy };
                    if self.get_raw(test_pos).is_some_and(|cell| cell.has_roll) {
                        count_adjacent += 1;
                        if count_adjacent >= 5 {
                            break 'outer;
                        }
                    }
                }
            }
        }
        // A roll always counts itself
        self.get_mut_raw(pos).unwrap().is_accessible_cached = count_adjacent < 4 + 1;
    }
    pub fn update_all(&mut self) {
        for y in 0..self.height() {
            for x in 0..self.width() {
                let pos = Pos { x: x as Scalar, y: y as Scalar };
                self.update_cell(pos);
            }
        }
    }
    pub fn remove_accessible(&mut self) -> u64 {
        let mut removed = 0;
        for y in 0..self.height() {
            for x in 0..self.width() {
                let pos = Pos { x: x as Scalar, y: y as Scalar };
                let cell = self.get_mut_raw(pos).unwrap();
                if cell.has_roll && cell.is_accessible_cached {
                    removed += 1;
                    cell.has_roll = false;
                    cell.is_accessible_cached = false;
                }
            }
        }
        removed
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct Cell {
    has_roll: bool,
    is_accessible_cached: bool, 
}
impl Debug for Cell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.is_accessible_cached && self.has_roll {
            write!(f, "x")
        } else if self.has_roll {
            write!(f, "@")
        } else {
            write!(f, ".")
        }
    }
}

type Scalar = i16;

pub fn part1(input: &str) -> u64 {
    let mut map = parse_input(input);
    // println!("{map:?}");
    map.update_all();
    map.remove_accessible()
}

pub fn part2(input: &str) -> u64 {
    let mut map = parse_input(input);
    let mut total = 0;
    loop {
        map.update_all();
        // println!("{map:?}");
        let removed = map.remove_accessible();
        if removed == 0 { break }
        total += removed;
    }
    total
}

fn parse_input(input: &str) -> Map {
    Map {
        rows: input.lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .map(|l| l.chars().map(|c| match c {
                '@' => Cell { has_roll: true, is_accessible_cached: false },
                '.' => Cell { has_roll: false, is_accessible_cached: false },
                _ => unreachable!(),
            }).collect())
            .collect(),
    }
}
