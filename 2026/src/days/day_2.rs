pub fn solve(input: String, part: u8) -> u64 {
    match part {
        1 => return part_1(input),
        2 => return part_2(input),
        _ => panic!("Only 1 or 2 are valid entries")
    }
}

fn part_1(input: String) -> u64 {
    let pattern = "roygbv";
    let mut distance = 0;
    for char in input.chars() {
        let waypoint_position = pattern.chars().position(|c| c == char).unwrap();
        let current_waypoint = distance % pattern.len();
        print!("waypoint: {waypoint_position}, current: {current_waypoint}, distance: {distance}\n");
        if waypoint_position <= current_waypoint {
            distance += pattern.len() - (current_waypoint - waypoint_position);
        }
        else {
            distance += waypoint_position - current_waypoint;
        }
    }
    return distance as u64;
}

fn part_2(input: String) -> u64 {
    todo!()
}