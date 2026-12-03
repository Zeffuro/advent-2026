use super::{Day, DayEntry};

pub struct Day02;

pub fn get_distance (input_bytes: &[u8]) -> u16 {
    let mut pos: u16 = 0;

    for &byte in input_bytes {
        let target: u8 = match byte {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => 0 // This should never happen lol,
        };

        let cur = (pos % 6) as u8;
        let diff = (target + 6 - cur) % 6;
        let steps: u16 = if diff == 0 {
            6
        } else {
            diff.into()
        };
        pos += steps;
    }

    pos
}

pub fn max_distance(input_bytes: &[u8]) -> u64 {
    let mut counts = [0u32; 6];

    for &b in input_bytes {
        match b {
            b'r' => counts[0] += 1,
            b'o' => counts[1] += 1,
            b'y' => counts[2] += 1,
            b'g' => counts[3] += 1,
            b'b' => counts[4] += 1,
            b'v' => counts[5] += 1,
            _ => {}
        }
    }

    let mut pos: u8 = 0;
    let mut dist: u64 = 0;

    loop {
        let current = usize::from(pos);
        if counts[current] > 0 {
            dist += u64::from(counts[current]) * 6;
            counts[current] = 0;
        }

        let mut best_target: Option<u8> = None;
        let mut best_steps: u8 = 0;

        for target in 0..6u8 {
            if counts[usize::from(target)] == 0 {
                continue;
            }
            let diff = (target + 6 - pos) % 6;
            let steps = if diff == 0 { 6 } else { diff };
            if steps > best_steps {
                best_steps = steps;
                best_target = Some(target);
            }
        }

        match best_target {
            Some(target) => {
                dist += u64::from(best_steps);
                counts[usize::from(target)] -= 1;
                pos = target;
            }
            None => break,
        }
    }

    dist
}

impl Day for Day02 {
    fn part1(&self, input: &str) -> String {
        get_distance(input.as_bytes()).to_string()
    }

    fn part2(&self, input: &str) -> String {
        max_distance(input.as_bytes()).to_string()
    }
}

inventory::submit!(DayEntry {
    day: 2,
    make: || Box::new(Day02),
});