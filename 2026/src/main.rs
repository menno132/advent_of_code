mod days;

use days::{day_1};
use std::env;
use std::fs;

fn main() -> Result<(), std::io::Error> {
    let args: Vec<String> = env::args().collect();
    let day = &args[1];
    let part = args[2].parse::<u8>().unwrap();

    let cwd = env::current_dir().unwrap();
    let file_path = cwd.join("data").join(format!("day_{}.txt", day));
    let challenge_input = fs::read_to_string(file_path)?;
    let challenge_input = challenge_input.lines();

    match day.as_str() {
        "1" => day_1::solve(challenge_input, part),
        _ => unimplemented!()
    };

    Ok(())
}