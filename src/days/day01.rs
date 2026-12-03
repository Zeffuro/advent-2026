use super::{Day, DayEntry};

pub struct Day01;

pub fn most_common_three(counts: &[u16]) -> [(u16, u16); 3] {
    let mut top3: [(u16, u16); 3] = [(0, 0); 3];

    for (id, &count) in counts.iter().enumerate() {
        let id = id as u16;
        if count > top3[2].1 {
            if count > top3[0].1 {
                top3[2] = top3[1];
                top3[1] = top3[0];
                top3[0] = (id, count);
            } else if count > top3[1].1 {
                top3[2] = top3[1];
                top3[1] = (id, count);
            } else {
                top3[2] = (id, count);
            }
        }
    }

    top3
}

pub fn least_common_three(counts: &[u16]) -> [(u16, u16); 3] {
    let mut bot3: [(u16, u16); 3] = [(0, u16::MAX); 3];

    for (id, &count) in counts.iter().enumerate() {
        if count == 0 {
            continue;
        }
        
        let id = id as u16;
        if count < bot3[2].1 {
            if count < bot3[0].1 {
                bot3[2] = bot3[1];
                bot3[1] = bot3[0];
                bot3[0] = (id, count);
            } else if count < bot3[1].1 {
                bot3[2] = bot3[1];
                bot3[1] = (id, count);
            } else {
                bot3[2] = (id, count);
            }
        }
    }

    bot3
}

impl Day for Day01 {
    fn part1(&self, input: &str) -> String {
        let mut counts = [0u16; 1000];

        for line in input.lines() {
            let id: u16 = line.trim().parse().unwrap();
            counts[id as usize] += 1;
        }

        let top3 = most_common_three(&counts);
        let answer = u32::from(top3[0].0) * u32::from(top3[1].0) * u32::from(top3[2].0);
        answer.to_string()
    }

    fn part2(&self, input: &str) -> String {
        let mut counts = [0u16; 1000];

        for line in input.lines() {
            let id: u16 = line.trim().parse().unwrap();
            counts[id as usize] += 1;
        }

        let bot3 = least_common_three(&counts);
        let answer = u32::from(bot3[0].0) * u32::from(bot3[1].0) * u32::from(bot3[2].0);
        answer.to_string()
    }
}

inventory::submit!(DayEntry {
    day: 1,
    make: || Box::new(Day01),
});