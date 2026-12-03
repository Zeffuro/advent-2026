use super::{Day, DayEntry};

pub struct DayXX;

impl Day for DayXX {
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
    day: XX,
    make: || Box::new(DayXX),
});