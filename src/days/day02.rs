use super::{Day, DayEntry};

pub struct Day02;

impl Day for Day02 {
    fn part1(&self, input: &str) -> String {
        let _ = input;
        "todo".to_string()
    }

    fn part2(&self, input: &str) -> String {
        let _ = input;
        "todo".to_string()
    }
}

inventory::submit!(DayEntry {
    day: 2,
    make: || Box::new(Day02),
});