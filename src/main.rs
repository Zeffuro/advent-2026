use advent_2026::days;

fn main() {
    let day = match std::env::args().nth(1) {
        Some(arg) => match arg.trim_start_matches("day").parse::<u8>() {
            Ok(d) => Some(d),
            Err(_) => {
                eprintln!("Usage: cargo run -- [day]");
                std::process::exit(1);
            }
        },
        None => None,
    };

    if let Err(err) = days::run_day(day) {
        eprintln!("{err}");
        std::process::exit(1);
    }
}