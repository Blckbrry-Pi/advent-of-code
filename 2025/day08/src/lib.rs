aoc_tools::aoc_sol!(day08 2025: part1, part2);
aoc_tools::pos3!(i64);

#[derive(Debug, Clone)]
struct JunctionBox {
    pos: Pos3,
    closest: Vec<(usize, i64)>,
    circuit_number: usize,
}

pub fn part1(input: &str) -> u64 {
    const CONNECTIONS: usize = 1000;

    let mut junction_boxes = parse_input(input);
    for a in 0..junction_boxes.len() {
        let (before, rest) = junction_boxes.split_at_mut(a);
        let (this, after) = rest.split_first_mut().unwrap();
        this.closest = Vec::with_capacity(before.len() + after.len());

        let other_boxes_iter = before.iter().enumerate().chain(
            after.iter().enumerate().map(|(i, v)| (i + a + 1, v))
        );

        this.closest = other_boxes_iter.map(|(i, other)| (i, this.pos.sub(other.pos).mag_sq())).collect();
        this.closest.sort_by_key(|(_, dist)| -*dist);
    }
    // println!("{junction_boxes:?}");
    for _ in 0..CONNECTIONS {
        // println!("{i}");
        let mut best_pair = (0, 0);
        let mut best_sq_dist = i64::MAX;
        for a in 0..junction_boxes.len()-1 {
            let min_sq_dist = junction_boxes[a].closest.last().unwrap().1;
            if min_sq_dist < best_sq_dist {
                best_sq_dist = min_sq_dist;
                best_pair = (a, junction_boxes[a].closest.last().unwrap().0);
            }
        }

        junction_boxes[best_pair.0].closest.pop();
        junction_boxes[best_pair.1].closest.pop();

        let target = junction_boxes[best_pair.0].circuit_number;
        let to_reassign = junction_boxes[best_pair.1].circuit_number;
        for i in 0..junction_boxes.len() {
            if junction_boxes[i].circuit_number == to_reassign {
                junction_boxes[i].circuit_number = target;
            }
        }
    }

    let mut counts = HashMap::<usize, u64>::new();
    for jbox in junction_boxes {
        *counts.entry(jbox.circuit_number).or_default() += 1;
    }
    let mut counts: Vec<_> = counts.into_values().collect();
    counts.sort();
    counts[counts.len()-3..].iter().copied().product()
}

pub fn part2(input: &str) -> i64 {
    let junction_boxes = parse_input(input);
    let mut highest_min_sq_dist = 0;
    let mut highest_min_conn = (0, 1);
    for a in 0..junction_boxes.len()-1 {
        let mut min_sq_dist = i64::MAX;
        let mut min_conn = a+1;
        for b in 0..junction_boxes.len() {
            if a == b { continue }
            let sq_dist = junction_boxes[a].pos.sub(junction_boxes[b].pos).mag_sq();
            if sq_dist < min_sq_dist {
                min_sq_dist = sq_dist;
                min_conn = b;
            }
        }
        if min_sq_dist > highest_min_sq_dist {
            highest_min_sq_dist = min_sq_dist;
            highest_min_conn = (a, min_conn);
        }
    }
    junction_boxes[highest_min_conn.0].pos.x * junction_boxes[highest_min_conn.1].pos.x
}

fn parse_input(input: &str) -> Vec<JunctionBox> {
    input.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .enumerate()
        .map(|(n, l)| {
            let (x, rest) = l.split_once(',').unwrap();
            let (y, z) = rest.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            let z = z.parse().unwrap();
            JunctionBox {
                pos: Pos3 { x, y, z },
                closest: vec![],
                circuit_number: n,
            }
        })
        .collect()
}
