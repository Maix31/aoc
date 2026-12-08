fn main() {
    // `cargo run -p aoc2026 -- day03`, or no argument for the latest day
    let day = match std::env::args().nth(1) {
        Some(name) => aoc2026::DAYS.iter().find(|d| d.name == name),
        None => aoc2026::DAYS.last(),
    }
    .expect("unknown day");

    println!("part_1: {}", (day.part_1)(day.input));
    println!("part_2: {}", (day.part_2)(day.input));
}
