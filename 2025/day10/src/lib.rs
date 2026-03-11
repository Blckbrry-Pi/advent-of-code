use aoc_tools::math::{Rational, Zero};

aoc_tools::aoc_sol!(day10 2025: part1, part2);

type Scalar = i64;

#[derive(Clone, PartialEq, Eq)]
struct AugmentedMatrix {
    rows: Vec<Vec<Rational<Scalar>>>,
}
impl Debug for AugmentedMatrix {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut max_width = 1;
        for row in &self.rows {
            for cell in row {
                max_width = max_width.max(format!("{cell:?}").len());
            }
        }
        for i in 0..self.rows.len() {
            if i != 0 { writeln!(f)?; }
            if i == 0 {
                write!(f, "⎡ ")
            } else if i == self.rows.len() - 1 {
                write!(f, "⎣ ")
            } else {
                write!(f, "⎢ ")
            }?;
            for (x, cell) in self.rows[i].iter().enumerate() {
                if x == self.rows[i].len() - 1 {
                    write!(f, ": ")?;
                }
                write!(f, "{cell:max_width$?} ")?;
            }
            if i == 0 {
                write!(f, "⎤")
            } else if i == self.rows.len() - 1 {
                write!(f, "⎦")
            } else {
                write!(f, "⎥")
            }?;
        }
        Ok(())
    }
}
impl AugmentedMatrix {
    pub fn for_machine(m: &Machine) -> Self {
        let mut output = Self {
            rows: vec![vec![Rational::ZERO; m.buttons.len() + 1]; m.joltages.len()],
        };
        for (x, button) in m.buttons.iter().enumerate() {
            for y in 0..m.joltages.len() as u8 {
                if button.has(y) {
                    output.rows[y as usize][x] = Rational::ONE;
                }
            }
        }
        for (y, value) in m.joltages.iter().enumerate() {
            *output.rows[y].last_mut().unwrap() = Rational::whole(*value as Scalar);
        }
        output
    }
    /// From https://en.wikipedia.org/wiki/Gaussian_elimination#Pseudocode
    pub fn to_row_echelon_form(&mut self) {
        let mut pivot_row = 0;
        let mut pivot_col = 0;
        while pivot_row < self.rows.len() && pivot_col < self.rows[0].len() - 1 {
            let mut chosen_row = pivot_row;
            for test_row in pivot_row..self.rows.len() {
                let curr_val = self.rows[chosen_row][pivot_col].abs();
                let new_val = self.rows[test_row][pivot_col].abs();
                if new_val > curr_val {
                    chosen_row = test_row;
                }
            }
            if self.rows[chosen_row][pivot_col].is_zero() {
                pivot_col += 1;
                continue;
            }

            self.rows.swap(pivot_row, chosen_row);
            for row_i in pivot_row + 1..self.rows.len() {
                let f = self.rows[row_i][pivot_col] / self.rows[pivot_row][pivot_col];
                self.rows[row_i][pivot_col] = Rational::ZERO;
                for col_j in pivot_col + 1..self.rows[0].len() {
                    let new_val = self.rows[row_i][col_j] - self.rows[pivot_row][col_j] * f;
                    self.rows[row_i][col_j] = new_val;
                }
            }
            pivot_row += 1;
            pivot_col += 1;
        }
    }
    pub fn to_reduced_row_echelon_form(&mut self) {
        for row_i in (0..self.rows.len()).rev() {
            if self.rows[row_i].iter().all(|v| v.is_zero()) { continue }

            // Find the leading entry column and value
            let mut pivot_col = 0;
            let mut pivot_val = Rational::ZERO;
            for col_j in 0..self.rows[row_i].len() - 1 {
                if !self.rows[row_i][col_j].is_zero() {
                    pivot_col = col_j;
                    pivot_val = self.rows[row_i][col_j];
                    break;
                }
            }

            // Divide the pivot row by the 
            for cell in &mut self.rows[row_i][pivot_col..] {
                *cell = *cell / pivot_val;
            }

            for prev_row in 0..row_i {
                let prev_row_coeff = self.rows[prev_row][pivot_col];
                for col_j in 0..self.rows[0].len() {
                    let new_val = self.rows[prev_row][col_j] - self.rows[row_i][col_j] * prev_row_coeff;
                    self.rows[prev_row][col_j] = new_val;
                }
            }
        }
    }
    pub fn drop_empty(&mut self) {
        for row_i in 0..self.rows.len() {
            if self.rows[row_i].iter().all(|v| v.is_zero()) {
                self.rows.drain(row_i..);
                return;
            }
        }
    }
    pub fn shuffle_free_cols(&mut self) {
        let mut free_cols = vec![];
        if self.rows[0][0].is_zero() {
            free_cols.push(0);
        }
        for col_j in 1..self.rows[0].len()-1 {
            let mut lowest = 0;
            for row_i in 0..self.rows.len() {
                if !self.rows[row_i][col_j].is_zero() {
                    lowest = row_i;
                }
            }
            if self.rows[lowest][0..col_j].iter().any(|&v| !v.is_zero()) {
                free_cols.push(col_j);
            }
        }
        free_cols.reverse();
        for free_col in free_cols {
            for row in &mut self.rows {
                let constant = row.pop().unwrap();
                let removed = row.remove(free_col);
                row.push(removed);
                row.push(constant);
            }
        }

        // Perform insertion sort on the free variable columns (max 3) so that
        // those with the highest number of zeros are first. 
        //
        // This optimization was intended kind of as a crapshoot, but it
        // actually shaved off 29% of the execution time.
        for i in self.rows.len()+1..self.rows[0].len()-1 {
            let curr: usize = self.rows.iter().filter(|r| r[i].is_zero()).count();
            for j in (self.rows.len()..i).rev() {
                let cmp: usize = self.rows.iter().filter(|r| r[j].is_zero()).count();
                if curr < cmp {
                    for row in self.rows.iter_mut() {
                        row.swap(j, j+1);
                    }
                }
            }
        }
    }
    pub fn check(&self, chosen: &mut Vec<Scalar>, remaining: Scalar) -> Result<Option<Scalar>, ()> {
        let free_var_count = (self.rows[0].len() - 1) - self.rows.len();

        let mut total = chosen.iter().copied().sum::<Scalar>();
        let mut is_done = true;
        for row in &self.rows {
            'outer: {
                let mut rem_sum = *row.last().unwrap();
                for free_idx in 0..free_var_count {
                    let free_coeff = row[self.rows.len() + free_idx];
                    if free_coeff.is_zero() { continue }

                    if free_idx >= chosen.len() {
                        if free_var_count - chosen.len() == 1 {
                            // These are all quick-to-check heuristics that
                            // speed up the process of rejecting bad early free
                            // variable values.
                            // From benchmarking, the last heuristic is the most
                            // impactful, giving about a 30% speedup as compared
                            // to not having it.
                            if !rem_sum.is_whole() && free_coeff.is_whole() { return Err(()); }
                            if rem_sum.is_neg() {
                                if !free_coeff.is_neg() { return Err(()); }
                                if (rem_sum - free_coeff * Rational::from(remaining)).is_neg() { return Err(()); }
                            }
                        }
                        is_done = false;
                        break 'outer;
                    }
                    let free_val = chosen[free_idx];

                    rem_sum = rem_sum - free_coeff * Rational::from(free_val);
                }
                if rem_sum.is_neg() || !rem_sum.is_whole() {
                    return Err(());
                }
                if is_done {
                    total += rem_sum.n();
                }
            }
        }

        Ok(is_done.then_some(total))
    }
    pub fn solve_free_sum(&self, chosen: &mut Vec<Scalar>, total: Scalar) -> Option<Scalar> {
        let free_var_count = (self.rows[0].len() - 1) - self.rows.len();
        assert!(free_var_count < 4);
        if chosen.len() < free_var_count {
            let chosen_sum = chosen.iter().copied().sum::<Scalar>();
            let remaining = total - chosen_sum;
            if free_var_count == 1 {
                chosen.push(remaining);
                let output = self.solve_free_sum(chosen, total);
                chosen.pop();
                return output;
            } else {
                if self.check(chosen, remaining).is_err() { return None; }

                let stale_threshold = (free_var_count - chosen.len()) as Scalar * self.rows.len() as Scalar;
                let mut best_seen = None;
                let mut last_updated = 0;
                for new_choice in 0..remaining {
                    chosen.push(new_choice);
                    let new_val = self.solve_free_sum(chosen, total);
                    chosen.pop();
                    match (new_val, best_seen) {
                        // Update cases
                        (Some(new_val), Some(curr_val)) if new_val < curr_val => {
                            best_seen = Some(new_val);
                            last_updated = new_choice;
                        },
                        (Some(new_val), None) => {
                            best_seen = Some(new_val);
                            last_updated = new_choice;
                        },

                        // Done cases
                        (Some(_), Some(_)) if new_choice - last_updated > stale_threshold => break,
                        (None, Some(_)) if new_choice - last_updated > stale_threshold => break,

                        // Do nothing cases
                        _ => (),
                    }
                }
                return best_seen;
            }
        }
        self.check(chosen, 0).ok().flatten()
    }
    pub fn solve(&self, max: Scalar) -> Option<Scalar> {
        let free_vars = (self.rows[0].len() - 1) - self.rows.len();
        let stale_threshold = free_vars as Scalar * self.rows.len() as Scalar;

        if free_vars == 0 { return self.solve_free_sum(&mut vec![], 0); }

        let mut best_seen = None;
        let mut last_updated = 0;
        let mut chosen = Vec::with_capacity(free_vars);
        for i in 0..max {
            let new_val = self.solve_free_sum(&mut chosen, i);
            match (new_val, best_seen) {
                // Update cases
                (Some(new_val), Some(curr_val)) if new_val < curr_val => {
                    best_seen = Some(new_val);
                    last_updated = i;
                },
                (Some(new_val), None) => {
                    best_seen = Some(new_val);
                    last_updated = i;
                },

                // Done cases
                (Some(_), Some(_)) if i - last_updated > stale_threshold && free_vars > 1 => break,
                (None, Some(_)) if i - last_updated > stale_threshold && free_vars > 1 => break,

                // Do nothing cases
                _ => (),
            }
        }
        best_seen
    }
}

#[derive(Clone, PartialEq, Eq)]
struct ToggleSet(u16);
impl ToggleSet {
    const MAX: u8 = u16::BITS as u8 - 1;
    pub fn from_iter(iter: impl IntoIterator<Item = u8>) -> Self {
        iter.into_iter().fold(
            Self(0),
            |curr, new| {
                debug_assert!(new <= Self::MAX);
                ToggleSet(curr.0 | (1 << new))
            },
        )
    }
    pub fn flip(self, other: &Self) -> Self {
        Self(self.0 ^ other.0)
    }
    pub fn has(&self, bit: u8) -> bool {
        (self.0 >> bit) & 0b1 == 0b1
    }
}

#[derive(Clone, PartialEq, Eq)]
struct Machine {
    target: (ToggleSet, u8),
    buttons: Vec<ToggleSet>,
    joltages: Vec<i16>,
}
impl Debug for Machine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "[")?;
        for i in 0..self.target.1 {
            if self.target.0.has(i) {
                write!(f, "#")?;
            } else {
                write!(f, ".")?;
            }
        }
        write!(f, "]")?;
        for button in &self.buttons {
            write!(f, " (")?;
            let mut is_first = true;
            for i in 0..ToggleSet::MAX {
                if !button.has(i) { continue }
                if !is_first {
                    write!(f, ",")?;
                }
                is_first = false;
                write!(f, "{i}")?;
            }
            write!(f, ")")?;
        }
        write!(f, " {{")?;
        for i in 0..self.joltages.len() {
            if i != 0 { write!(f, ",")?; }
            write!(f, "{}", self.joltages[i])?;
        }
        write!(f, "}}")
    }
}

pub fn part1(input: &str) -> u32 {
    let machines = parse_input(input);
    let mut total = 0;
    for machine in machines {
        let max = 2_u32.pow(machine.buttons.len() as u32);
        let mut best = max - 1;
        for i in 0..max {
            if i.count_ones() >= best.count_ones() { continue }
            let mut curr = ToggleSet(0);
            for b in 0..machine.buttons.len() {
                if (i >> b) & 0b1 == 0b0 { continue }
                curr = curr.flip(&machine.buttons[b]);
            }
            if curr == machine.target.0 {
                best = i;
            }
        }
        total += best.count_ones();
    }
    total
}

pub fn part2(input: &str) -> Scalar {
    let machines = parse_input(input);
    let mut total = 0;
    for machine in machines {
        let mut matrix = AugmentedMatrix::for_machine(&machine);
        matrix.to_row_echelon_form();
        matrix.to_reduced_row_echelon_form();
        matrix.drop_empty();
        matrix.shuffle_free_cols();

        let max: i16 = machine.joltages.iter().copied().sum();
        let solution = matrix.solve(max as Scalar);
        total += solution.unwrap();
    }
    total
}

fn parse_input(input: &str) -> Vec<Machine> {
    input.lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            let (target, rest) = l.split_once("] ").unwrap();
            let (buttons, joltages) = rest.split_once(" {").unwrap();
            let target = target.strip_prefix('[').unwrap();
            let joltages = joltages.strip_suffix('}').unwrap();

            let target_set = ToggleSet::from_iter(
                target.chars()
                    .enumerate()
                    .filter_map(|(i, c)| (c == '#').then_some(i as u8))
            );
            let target = (target_set, target.len() as u8);

            let buttons: Vec<_> = buttons.split(' ')
                .map(|l| l.strip_prefix('(').unwrap().strip_suffix(')').unwrap())
                .map(|b| ToggleSet::from_iter(
                    b.split(',').map(|v| v.parse().unwrap()),
                ))
                .collect();

            let joltages = joltages.split(',').map(|j| j.parse().unwrap()).collect();

            Machine {
                target,
                buttons,
                joltages,
            }
        })
        .collect()
}
