use std::collections::HashMap;

pub fn solve(input: String, part: u8) -> u64 {
    let input = input.lines();
    let mut challenge_input = Vec::<u64>::new();
    for line in input.into_iter(){
        challenge_input.push(line.parse::<u64>().unwrap());
    }

    match part {
        1 => return part_1(challenge_input),
        2 => return part_2(challenge_input),
        _ => panic!("Only 1 or 2 are valid entries")
    }
}

fn part_1(input: Vec<u64>) -> u64 {
    let mut occurrences  = HashMap::new();
    for id in input.into_iter() {
        occurrences.entry(id).and_modify(|e: &mut u64| { *e += 1 }).or_insert(1);
    }
    let mut sorted_ids: Vec<_> = occurrences.iter().collect();
    sorted_ids.sort_by(|a, b| b.1.cmp(a.1));
    return sorted_ids.iter().take(3).map(|(k, _)| *k).product::<u64>();
}

fn part_2(input: Vec<u64>) -> u64 {
    let mut occurrences  = HashMap::new();
    for id in input.into_iter() {
        occurrences.entry(id).and_modify(|e: &mut u64| { *e += 1 }).or_insert(1);
    }
    let mut sorted_ids: Vec<_> = occurrences.iter().collect();
    sorted_ids.sort_by(|a, b| b.1.cmp(a.1));
    return sorted_ids.iter().rev().take(3).map(|(k, _)| *k).product::<u64>();
}