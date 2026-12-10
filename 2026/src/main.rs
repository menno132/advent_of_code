use std::env;
use std::fs::File;
use std::path::Path;

fn main() {
    let args: Vec<String> = env::args().collect();

    let mut day_input = "day_".to_owned();
    let day = &args[1];
    day_input.push_str(day);
    day_input.push_str("/input.txt");
    let challenge_input = File::open(day_input);
    println!("{:?}", challenge_input);
    let part = &args[2];

    println!("In file {part}");
}