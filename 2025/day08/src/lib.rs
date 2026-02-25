aoc_tools::aoc_sol!(day08 2025: part1, part2);

aoc_tools::pos3!(i64);
impl Pos3 {
    pub fn round(&self, factor: i64) -> Self {
        Self {
            x: self.x / factor,
            y: self.y / factor,
            z: self.z / factor,
        }
    }
    pub fn moore_neighborhood(self) -> impl Iterator<Item = Self> {
        (0..27).map(move |i| {
            let ix = i / 9 % 3;
            let iy = i / 3 % 3;
            let iz = i / 1 % 3;

            let dx = ix - 1;
            let dy = iy - 1;
            let dz = iz - 1;

            let x = self.x + dx;
            let y = self.y + dy;
            let z = self.z + dz;

            Self { x, y, z }
        })
    }
}

#[derive(Debug, Clone)]
struct JunctionBox {
    pos: Pos3,
    connections: HashSet<usize>,
    circuit_number: usize,
}

fn closest_samples(boxes: &[JunctionBox]) -> i64 {
    let mut min_sq_dist = i64::MAX;
    let mut counted = 0;

    let iter_a = std::iter::repeat(0..boxes.len()).flatten();
    let iter_b = std::iter::repeat(1..boxes.len() - 1).flatten().skip(43).map(|v| v * 1_000_003 % boxes.len());

    let max_tries = boxes.len().pow(2);
    for (a, b) in iter_a.zip(iter_b).take(max_tries) {
        if a == b { continue }
        if boxes[a].connections.contains(&b) { continue }

        let sq_dist = boxes[a].pos.sub(boxes[b].pos).mag_sq();
        min_sq_dist = min_sq_dist.min(sq_dist);

        counted += 1;
        if counted >= boxes.len() * 10 { break }
    }

    let isqrt = min_sq_dist.isqrt();
    if isqrt * isqrt < min_sq_dist {
        isqrt + 1
    } else {
        isqrt
    }
}

// Using https://en.wikipedia.org/wiki/Closest_pair_of_points_problem#Linear-time_randomized_algorithms
fn build_table(boxes: &[JunctionBox]) -> (HashMap<Pos3, Vec<usize>>, i64) {
    let round_factor = closest_samples(boxes).max(1) * 2;
    let mut output_table = HashMap::<Pos3, Vec<_>>::new();
    for (i, jbox) in boxes.iter().enumerate() {
        output_table.entry(jbox.pos.round(round_factor)).or_default().push(i);
    }
    (output_table, round_factor)
}

pub fn part1(input: &str) -> u64 {
    const CONNECTIONS: usize = 1000;

    let mut junction_boxes = parse_input(input);

    let mut connections_made = 0;
    while connections_made < CONNECTIONS {
        let (table, round_factor) = build_table(&junction_boxes);
    
        let mut all = vec![];
        for a in 0..junction_boxes.len() {
            let a_box = &junction_boxes[a];
    
            for key_to_consider in a_box.pos.round(round_factor).moore_neighborhood().skip(13) {
                let Some(possible_neighbors) = table.get(&key_to_consider) else { continue };
    
                for &b in possible_neighbors {
                    if a_box.pos.round(round_factor) == key_to_consider && a >= b { continue }
                    if a_box.connections.contains(&b) { continue }
    
                    let b_pos = junction_boxes[b].pos;
                    let sq_dist = a_box.pos.sub(b_pos).mag_sq();
                    if sq_dist <= round_factor * round_factor {
                        all.push((sq_dist, (a, b)));
                    }
                }
            }
        }
        all.sort_by_key(|(dist, _)| *dist);
        for (_, (a, b)) in all.into_iter().take(CONNECTIONS - connections_made) {
            junction_boxes[a].connections.insert(b);
            junction_boxes[b].connections.insert(a);

            let target = junction_boxes[a].circuit_number;
            let to_reassign = junction_boxes[b].circuit_number;
            for jbox in &mut junction_boxes {
                if jbox.circuit_number == to_reassign {
                    jbox.circuit_number = target;
                }
            }

            connections_made += 1;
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
                connections: HashSet::new(),
                circuit_number: n,
            }
        })
        .collect()
}
