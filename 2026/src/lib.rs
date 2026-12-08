pub struct Day {
    pub name: &'static str,
    pub input: &'static str,
    pub part_1: fn(&str) -> String,
    pub part_2: fn(&str) -> String,
}

macro_rules! days {
    ($($day:ident),*) => {
        $(pub mod $day;)*

        pub const DAYS: &[Day] = &[$(Day {
            name: stringify!($day),
            input: include_str!(concat!("../inputs/", stringify!($day), ".txt")),
            part_1: |input| $day::part_1(input).to_string(),
            part_2: |input| $day::part_2(input).to_string(),
        }),*];
    };
}

days!(day01);
