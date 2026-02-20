aoc_tools::aoc_sol!(day07 2025: part1, part2);
aoc_tools::map_struct!(Map of bool, pos Scalar; +y => D);

type Scalar = i16;

pub fn part1(input: &str) -> u64 {
    let (map, start) = parse_input(input);

    let mut total_splits = 0;
    let mut x_positions = HashSet::with_capacity(1);
    x_positions.insert(start.x);

    for y in start.y..map.height() as Scalar {
        let mut new_x_positions = HashSet::with_capacity(x_positions.len() + 4);
        for x in x_positions {
            if map.get_raw(Pos { x, y }) == Some(&true) {
                total_splits += 1;
                new_x_positions.insert(x - 1);
                new_x_positions.insert(x + 1);
            } else {
                new_x_positions.insert(x);
            }
        }
        x_positions = new_x_positions
    }
    total_splits
}

pub fn part2(input: &str) -> u64 {
    let (map, start) = parse_input(input);

    let mut x_positions = HashMap::with_capacity(1);
    x_positions.insert(start.x, 1_u64);
    
    for y in start.y..map.height() as Scalar {        
        let mut new_x_positions = HashMap::with_capacity(x_positions.len() + 4);

        for (x, count) in x_positions.drain() {
            if map.get_raw(Pos { x, y }) == Some(&true) {
                *new_x_positions.entry(x - 1).or_default() += count;
                *new_x_positions.entry(x + 1).or_default() += count;
            } else {
                *new_x_positions.entry(x).or_default() += count;
            }
        }
        x_positions = new_x_positions;
    }
    x_positions.into_values().sum()
}

fn parse_input(input: &str) -> (Map, Pos) {
    let mut start = Pos { x: 0, y: 0 };
    let map = Map {
        rows: input.lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .enumerate()
            .map(|(y, l)| l.chars()
                .enumerate()
                .map(|(x, c)| match c {
                    '.' => false,
                    '^' => true,
                    'S' => {
                        start = Pos { x: x as Scalar, y: y as Scalar };
                        false
                    },
                    _ => unreachable!(),
                })
                .collect()
            )
            .collect()
    };
    (map, start)
}
