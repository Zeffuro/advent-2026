use crate::utils::grid::ByteGrid;
use super::{Day, DayEntry};

pub struct Day03;

fn has_tree(grid: &ByteGrid<'_>, row: isize, col: isize) -> bool {
    if row < 0 || col < 0 {
        return false;
    }
    grid.get(row as usize, col as usize) == Some(b'#')
}

impl Day for Day03 {
    fn part1(&self, input: &str) -> String {
        let mut count: u16 = 0;

        let grid = ByteGrid::from_input(input);

        for row in 0..grid.height {
            let current_row = grid.row(row);
            for (col, &cell) in current_row.iter().enumerate() {
                if cell != b'#' {
                    continue;
                }

                let remaining_width = grid.width - 1 - col;
                for step in 1..=remaining_width {
                    if row + step >= grid.height {
                        break;
                    }

                    if grid.get(row, col + step) == Some(b'#') && grid.get(row + step, col) == Some(b'#') && grid.get(row + step, col + step) == Some(b'#')
                    {
                        count += 1;
                    }
                }
            }
        }

        count.to_string()
    }

    fn part2(&self, input: &str) -> String {
        let mut count: u16 = 0;

        let grid = ByteGrid::from_input(input);
        let height = grid.height as isize;
        let width = grid.width as isize;

        for r in 0..grid.height {
            let row = r as isize;
            for (c, &cell) in grid.row(r).iter().enumerate() {
                if cell != b'#' {
                    continue;
                }

                let col = c as isize;
                let max_delta_col = width - 1 - col;

                for delta_row in 0..=col {
                    for delta_col in 1..=max_delta_col {
                        let bottom_row = row + delta_row + delta_col;
                        if bottom_row >= height {
                            break;
                        }

                        let right_row = row + delta_row;
                        let right_col = col + delta_col;

                        let left_row = row + delta_col;
                        let left_col = col - delta_row;

                        let bottom_col = col + delta_col - delta_row;

                        if has_tree(&grid, right_row, right_col)
                            && has_tree(&grid, left_row, left_col)
                            && has_tree(&grid, bottom_row, bottom_col)
                        {
                            count += 1;
                        }
                    }
                }
            }
        }

        count.to_string()
    }
}

inventory::submit!(DayEntry {
    day: 3,
    make: || Box::new(Day03),
});