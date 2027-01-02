mod days;

use std::env;
use std::fs;

fn main() -> Result<(), std::io::Error> {
    let args: Vec<String> = env::args().collect();
    let day = &args[1];
    let part = args[2].parse::<u8>().unwrap();

    let cwd = env::current_dir().unwrap();
    let file_path = cwd.join("data").join(format!("day_{}.txt", day));
    let challenge_input = fs::read_to_string(file_path)?;
    
    let answer = match day.as_str() {
        "1" => days::day_1::solve(challenge_input, part),
        "2" => days::day_2::solve(challenge_input, part),
        "3" => days::day_3::solve(challenge_input, part),
        "4" => days::day_4::solve(challenge_input, part),
        "5" => days::day_5::solve(challenge_input, part),
        _ => unimplemented!()
    };
    
    print!("{}", answer);
    Ok(())
}