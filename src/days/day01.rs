use super::{Day, DayEntry};

pub struct Day01;

impl Day for Day01 {
    fn part1(&self, input: &str) -> String {
        let mut most_common_three: [(u16, u16); 3] = [(0, 0); 3];
        let mut counts = [0u16; 1000];

        for line in input.lines() {
            let id: u16 = line.trim().parse().unwrap();
            counts[id as usize] += 1;
        }

        for (id, &count) in counts.iter().enumerate() {
            let id = id as u16;
            if count > most_common_three[2].1 {
                if count > most_common_three[0].1 {
                    most_common_three[2] = most_common_three[1];
                    most_common_three[1] = most_common_three[0];
                    most_common_three[0] = (id, count);
                } else if count > most_common_three[1].1 {
                    most_common_three[2] = most_common_three[1];
                    most_common_three[1] = (id, count);
                } else {
                    most_common_three[2] = (id, count);
                }
            }
        }

        let answer = u32::from(most_common_three[0].0) * u32::from(most_common_three[1].0) * u32::from(most_common_three[2].0);
        answer.to_string()
    }

    fn part2(&self, input: &str) -> String {
        let _ = input;
        "todo".to_string()
    }
}

inventory::submit!(DayEntry {
    day: 1,
    make: || Box::new(Day01),
});