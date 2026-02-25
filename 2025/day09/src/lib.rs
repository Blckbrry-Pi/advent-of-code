aoc_tools::aoc_sol!(day09 2025: part1, part2);
aoc_tools::pos!(Scalar; +y => D);
type Scalar = i64;

pub fn part1(input: &str) -> Scalar {
    let tiles = parse_input(input);
    let mut best = 0;
    for a in 0..tiles.len() {
        for b in 0..tiles.len() {
            if a == b { continue }
            let (a, b) = (tiles[a], tiles[b]);
            let w = a.x.abs_diff(b.x) as Scalar + 1;
            let h = a.y.abs_diff(b.y) as Scalar + 1;
            let area = w * h;
            if area > best {
                best = area;
            }
        }
    }
    best
}

pub fn part2(input: &str) -> Scalar {
    let tiles = parse_input(input);

    // This solution doesn't allow for examples like this:
    // #>>>>#
    // ^....v
    // ^..#<#
    // ^..#>#
    // ^....v
    // #<<<<#
    for a in 0..tiles.len() {
        let b = (a + 1) % tiles.len();
        assert!(tiles[a].manhattan(tiles[b]) > 1);
    }

    let mut best = 0;
    for a in 0..tiles.len() {
        for b in a+1..tiles.len() {
            let (a, b) = (tiles[a], tiles[b]);
            let w = a.x.abs_diff(b.x) as Scalar + 1;
            let h = a.y.abs_diff(b.y) as Scalar + 1;
            let area = w * h;
            if area <= best { continue; }

            let m = Pos { x: a.x.min(b.x), y: a.y.min(b.y) };
            let n = Pos { x: a.x.max(b.x), y: a.y.max(b.y) };

            let mut intersected = false;
            for c in 0..tiles.len() {
                let d = (c + 1) % tiles.len();
                let (c, d) = (tiles[c], tiles[d]);
                let o = Pos { x: c.x.min(d.x), y: c.y.min(d.y) };
                let p = Pos { x: c.x.max(d.x), y: c.y.max(d.y) };
                
                if o.y == p.y {
                    // Horizontal
                    if m.y >= o.y || o.y >= n.y { continue }

                    let l_is_inside = m.x < o.x && o.x < n.x;
                    let r_is_inside = m.x < p.x && p.x < n.x;
                    let crosses = o.x <= m.x && n.x <= p.x;
                    intersected |= l_is_inside || r_is_inside || crosses;
                } else if o.x == p.x {
                    // Vertical
                    if m.x >= o.x || o.x >= n.x { continue }

                    let t_is_inside = m.y < o.y && o.y < n.y;
                    let b_is_inside = m.y < p.y && p.y < n.y;
                    let crosses = o.y <= m.y && n.y <= p.y;
                    intersected |= t_is_inside || b_is_inside || crosses;
                } else { unreachable!(); }

                if intersected { break }
            }

            if !intersected {
                best = area;
            }
        }
    }
    best
}

fn parse_input(input: &str) -> Vec<Pos> {
    input.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (x, y) = l.split_once(',').unwrap();
            let x = x.parse().unwrap();
            let y = y.parse().unwrap();
            Pos { x, y }
        })
        .collect()
}
