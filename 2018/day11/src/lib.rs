use std::collections::VecDeque;

aoc_tools::aoc_sol!(day11 2018: part1, part2);

// Following process at https://adventofcode.com/2018/day/11#:~:text=process:
// fn power_level(x: u32, y: u32, s: u32) -> i32 {
//     let rack_id = x + 10;
//     let power_level = rack_id * y;
//     let power_level = power_level + s;
//     let power_level = power_level * rack_id;

//     let power_level = (power_level / 100) % 10;
//     power_level as i32 - 5
// }

fn pl_finalize(pl_raw: u32) -> i32 {
    ((pl_raw / 100) % 10) as i32 - 5
}

fn get_col_sums(s: u32, x: u32, len: usize, chunk_size: usize) -> Vec<i32> {
    let y_offset = chunk_size as u32 - 1;
    let final_dims = len - (chunk_size-1);

    // Precalculate the square of the rack ID, the offset to the raw power level
    // provided by the serial number, and the difference in the raw power level
    // between newly added and to-be-subtracted running sum power level inputs
    let rack_id = x+10;
    let (rack_id_sq, serial_offset) = (rack_id*rack_id, rack_id*s);
    let y_offset_pl_offset = y_offset*rack_id_sq;

    let mut curr_sum: i32 = (1..chunk_size as u32).map(|y| pl_finalize(rack_id_sq * y + serial_offset)).sum();

    let mut new_row = Vec::with_capacity(final_dims);
    for y in chunk_size as u32..=len as u32 {
        // curr_sum += power_level(x, y, s);
        let pl_raw = rack_id_sq * y + serial_offset;
        curr_sum += pl_finalize(pl_raw);
        new_row.push(curr_sum);
        curr_sum -= pl_finalize(pl_raw - y_offset_pl_offset);
    }
    new_row
}

fn sums(s: u32, len: usize, chunk_size: usize) -> Vec<Vec<i32>> {
    let final_dims = len - (chunk_size-1);

    let mut cols = Vec::with_capacity(final_dims);
    let mut col_stack = VecDeque::with_capacity(chunk_size);
    let mut running_sum = vec![0; final_dims];

    for x in 1..=len as u32 {
        let new_row = get_col_sums(s, x, len, chunk_size);
        for i in 0..running_sum.len() {
            running_sum[i] += new_row[i];
        }
        col_stack.push_back(new_row);

        if col_stack.len() == chunk_size {
            cols.push(running_sum.clone());
            let output_row = col_stack.pop_front().unwrap();
            for i in 0..running_sum.len() {
                running_sum[i] -= output_row[i];
            }
            // for x in 0..output_row.len() {
            //     for i in 0..row_stack.len() {
            //         output_row[x] += row_stack[i][x];
            //     }
            // }
            // rows.push(output_row);
        }
    }
    cols
}

const GRID_DIM: usize = 300;

pub fn part1(input: &str) -> String {
    let serial = parse_input(input);
    let cols = sums(serial, GRID_DIM, 3);

    let mut best_pos = (0, 0);
    let mut best_val = i32::MIN;
    for x in 0..cols.len() {
        for y in 0..cols[x].len() {
            if cols[x][y] > best_val {
                best_pos = (x, y);
                best_val = cols[x][y];
            }
        }
    }

    format!("{},{}", best_pos.0+1, best_pos.1+1)
}

pub fn part2(input: &str) -> String {
    let serial = parse_input(input);

    let mut best_val = i32::MIN;
    let mut best_pos = (0, 0, 0);
    for chunk_size in (1..=300).rev() {
        if (chunk_size * chunk_size * 4) as i32 <= best_val { continue }

        let cols = sums(serial, GRID_DIM, chunk_size);

        for x in 0..cols.len() {
            for y in 0..cols[x].len() {
                if cols[x][y] > best_val {
                    best_pos = (x, y, chunk_size);
                    best_val = cols[x][y];
                }
            }
        }
    
    }
    format!("{},{},{}", best_pos.0+1, best_pos.1+1, best_pos.2)
}

fn parse_input(input: &str) -> u32 {
    input.trim().parse::<u32>().unwrap()
}
