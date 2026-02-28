use std::str::FromStr;

aoc_tools::aoc_sol!(day12 2025: part1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Transform {
    cw_rots: u8,
    flipped: bool,
}
impl Transform {
    pub fn get(&self, mut x: u8, mut y: u8) -> (u8, u8) {
        for _ in 0..self.cw_rots {
            (x, y) = (y, 2-x);
        }
        if self.flipped {
            (x, 2-y)
        } else {
            (x, y)
        }
    }
    pub fn transformed_set_for(shape: &Shape) -> Vec<Shape> {
        let mut transforms = HashSet::new();
        for cw_rots in 0..4 {
            for flipped in [false, true] {
                let t = Transform { cw_rots, flipped };
                transforms.insert(shape.transform(&t));
            }
        }
        transforms.into_iter().collect()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Shape([[bool; 3]; 3]);
impl Shape {
    fn transform(&self, t: &Transform) -> Self {
        Self(std::array::from_fn(|y| std::array::from_fn(|x| {
            let (x, y) = t.get(x as u8, y as u8);
            self.0[y as usize][x as usize]
        })))
    }
}
impl Debug for Shape {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for y in 0..3 {
            for x in 0..3 {
                if self.0[y][x] {
                    write!(f, "#")
                } else {
                    write!(f, ".")
                }?;
            }
            if y != 2 {
                writeln!(f)?;
            }
        }
        Ok(())
    }
}
impl FromStr for Shape {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        fn parse_line(l: &str) -> Result<[bool; 3], String> {
            let char_count = l.chars().count();
            if char_count != 3 {
                return Err(format!("Expected a line with 3 characters, got one with {char_count}"));
            }
            if l.len() != 3 {
                return Err("Expected only ASCII characters, got non-ASCII".to_string());
            }
            let l = l.as_bytes();
            let (a, b, c) = (l[0], l[1], l[2]);
            let a = match a {
                b'#' => true,
                b'.' => false,
                c => return Err(format!("Expected '#' or '.', got {:?}", c as char)),
            };
            let b = match b {
                b'#' => true,
                b'.' => false,
                c => return Err(format!("Expected '#' or '.', got {:?}", c as char)),
            };
            let c = match c {
                b'#' => true,
                b'.' => false,
                c => return Err(format!("Expected '#' or '.', got {:?}", c as char)),
            };
            Ok([a, b, c])
        }
        let Some((a, s)) = s.split_once('\n') else {
            return Err("Expected 3 lines, got one.".to_string());
        };
        let Some((b, c)) = s.split_once('\n') else {
            return Err("Expected 3 lines, got two.".to_string());
        };
        if c.contains('\n') {
            return Err("Expected 3 lines, got more than 3.".to_string());
        }
        let a = parse_line(a)?;
        let b = parse_line(b)?;
        let c = parse_line(c)?;
        Ok(Self([a, b, c]))
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Region {
    width: u8,
    height: u8,
    counts: Vec<u8>,
}
impl Region {
    pub fn can_maybe_fit(&self, shapes: &[Vec<Shape>]) -> bool {
        let mut total_needed = 0_usize;
        for (shape_id, &copies) in self.counts.iter().enumerate() {
            let shape = shapes[shape_id][0];
            let shape_count: usize = shape.0.iter().map(|r| r.iter().filter(|v| **v).count()).sum();
            total_needed += shape_count * copies as usize;
        }
        total_needed <= self.height as usize * self.width as usize
    }

    // #[inline(never)]
    pub fn can_fit_recursive(
        region: &mut [Vec<bool>],
        queue: &[(u8, &[Shape])],
        (prev_id, prev_placement): (u8, (u8, u8)),
    ) -> bool {

        let Some((&(shape_id, possibilities), queue_remaining)) = queue.split_first() else {
            return true;
        };
        let y_start = if prev_id == shape_id { prev_placement.1 } else { 0 };
        for y in y_start..region.len() as u8 - 2 {
            let x_start = if y == y_start && prev_id == shape_id { prev_placement.0 + 1 } else { 0 };
            for x in x_start..region[y as usize].len() as u8 - 2 {
                if possibilities[0].0[1][1] {
                    if region[y as usize + 1][x as usize + 1] {
                        continue
                    }
                }
                if region[y as usize][x as usize] {
                    if possibilities[0].0[0][0] && possibilities[0].0[0][2] && possibilities[0].0[2][0] && possibilities[0].0[2][2] {
                        continue
                    }
                }
                for t in 0..possibilities.len() {
                    let fits = 'test: {
                        for dy in 0..3 {
                            for dx in 0..3 {
                                if !possibilities[t].0[dy][dx] { continue }
                                let tx = x as usize + dx;
                                let ty = y as usize + dy;
                                if region[ty][tx] {
                                    break 'test false;
                                }
                            }
                        }
                        true
                    };
                    if !fits { continue }

                    for dy in 0..3 {
                        for dx in 0..3 {
                            if !possibilities[t].0[dy][dx] { continue }
                            let tx = x as usize + dx;
                            let ty = y as usize + dy;
                            region[ty][tx] = true;
                        }
                    }

                    if Region::can_fit_recursive(region, queue_remaining, (shape_id, (x, y))) {
                        return true;
                    }

                    for dy in 0..3 {
                        for dx in 0..3 {
                            if !possibilities[t].0[dy][dx] { continue }
                            let tx = x as usize + dx;
                            let ty = y as usize + dy;
                            region[ty][tx] = false;
                        }
                    }
                }
            }
        }

        false
    }
    pub fn can_fit(&self, shapes: &[Vec<Shape>]) -> bool {
        if !self.can_maybe_fit(shapes) { return false }
        let mut queue = vec![];
        for (shape_id, &count) in self.counts.iter().enumerate() {
            for _ in 0..count {
                queue.push((shape_id as u8, shapes[shape_id].as_slice()));
            }
        }
        Self::can_fit_recursive(
            &mut vec![vec![false; self.width as usize]; self.height as usize],
            &queue,
            (u8::MAX, (0, 0)),
        )
    }
}
impl Debug for Region {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}x{}:", self.width, self.height)?;
        for count in &self.counts {
            write!(f, " {count}")?;
        }
        Ok(())
    }
}
impl FromStr for Region {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let Some((dim, counts)) = s.split_once(": ") else {
            return Err("Expected a colon separating the dimension and the counts".to_string());
        };
        let Some((w, h)) = dim.split_once('x') else {
            return Err("Expected an 'x' separating the width and height of the dimension".to_string());
        };
        let w = w.parse::<u8>().map_err(|e| e.to_string())?;
        let h = h.parse::<u8>().map_err(|e| e.to_string())?;

        let mut counts_output = vec![];
        for part in counts.split(' ') {
            counts_output.push(part.parse::<u8>().map_err(|e| e.to_string())?);
        }
        Ok(Self {
            width: w,
            height: h,
            counts: counts_output,
        })
    }
}

pub fn part1(input: &str) -> i64 {
    let (shapes, regions) = parse_input(input);
    let shapes: Vec<_> = shapes.into_iter().map(|s| Transform::transformed_set_for(&s)).collect();

    let mut count = 0;
    for region in regions.into_iter() {
        // println!("{region:?}");
        // println!("{region:?} - {}", region.can_fit(&shapes));
        if region.can_fit(&shapes) {
            count += 1;
        }
    }

    count
}

pub fn part2(_input: &str) -> i64 { 0 }

fn parse_input(input: &str) -> (Vec<Shape>, Vec<Region>) {
    let (shapes, regions) = input.trim().rsplit_once("\n\n").unwrap();
    let shapes: Vec<Shape> = shapes.split("\n\n").map(|shape| {
        shape.split_once(":\n").unwrap().1.parse().unwrap()
    }).collect();
    let regions: Vec<Region> = regions.lines().map(|r| r.parse().unwrap()).collect();
    (shapes, regions)
}
