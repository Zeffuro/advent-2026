pub trait Day {
    fn part1(&self, input: &str) -> String;
    fn part2(&self, input: &str) -> String;
}

pub struct DayEntry {
    pub day: u8,
    pub make: fn() -> Box<dyn Day>,
}

inventory::collect!(DayEntry);

fn find_entry(target_day: Option<u8>) -> Result<&'static DayEntry, String> {
    let mut entries: Vec<&DayEntry> = inventory::iter::<DayEntry>.into_iter().collect();
    entries.sort_by_key(|e| e.day);

    match target_day {
        Some(d) => entries
            .into_iter()
            .find(|e| e.day == d)
            .ok_or_else(|| format!("Day {d} is not registered")),
        None => entries
            .into_iter()
            .last()
            .ok_or_else(|| "No days registered yet".to_string()),
    }
}

pub fn run_day(target_day: Option<u8>) -> Result<(), String> {
    let entry = find_entry(target_day)?;
    let solver = (entry.make)();

    let path = format!("inputs/day{:02}.txt", entry.day);
    let input = std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read {path}: {e}"))?;

    println!("=== Day {:02} ===", entry.day);
    println!("Part 1: {}", solver.part1(&input));
    println!("Part 2: {}", solver.part2(&input));

    Ok(())
}