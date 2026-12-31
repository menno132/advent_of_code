 pub fn solve(input: String, part: u8) -> u64 {
    let input = input.lines().map(|line| line.chars().collect()).collect();
    match part {
        1 => return part_1(input),
        2 => return part_2(input),
        _ => panic!("Only 1 or 2 are valid entries")
    }
}

fn count_straight_squares(input: &  Vec<Vec<char>>, row_index: usize, char_index: usize) -> u64 {
    let mut nr_of_squares = 0;
    if char_index >= input[row_index].len() - 1 {
        return 0;
    }
    for (mut distance, char) in input[row_index][char_index+1..].iter().enumerate() {
        distance += 1;
        if *char != '#' || row_index + distance >= input.len() {
            continue;
        }
        if input[row_index+distance][char_index] == '#' 
        && input[row_index+distance][char_index+distance] == '#'{
            nr_of_squares += 1;
        }
    }
    return nr_of_squares;
}

fn count_all_squares(input: &Vec<Vec<char>>, row_index: usize, char_index: usize) -> u64 {
    let mut nr_of_squares = 0;
    if char_index >= input[row_index].len() - 1 || row_index + 1 >= input.len() - 1 {
        return 0;
    }
    for (mut row_delta, row) in input[row_index+1..].iter().enumerate() {
        row_delta += 1;
        for (second_char_index, char) in row.iter().enumerate() {
            if *char != '#' || second_char_index > char_index {
                continue;
            }
            let char_delta = char_index - second_char_index;
            if input
            .get(row_index + char_delta)
            .and_then(|row| row.get(char_index + row_delta))
            .is_none_or(|&c| c != '#') {
                continue;
            }
            if input
            .get(row_index + row_delta + char_delta)
            .and_then(|row| row.get(second_char_index + row_delta))
            .is_none_or(|&c| c != '#') {
                continue;
            }
            nr_of_squares += 1;
        }
    }
    return nr_of_squares;
}

fn part_1(input: Vec<Vec<char>>) -> u64 {
    let mut nr_of_squares = 0;
    for (row_index, row) in input.iter().enumerate() {
        for (char_index, char) in row.iter().enumerate() {
            if *char == '#' {
                nr_of_squares += count_straight_squares(&input, row_index, char_index);
            }
        }
    }
    return nr_of_squares;
}

fn part_2(input: Vec<Vec<char>>) -> u64 {
    let mut nr_of_squares = 0;
    for (row_index, row) in input.iter().enumerate() {
        for (char_index, char) in row.iter().enumerate() {
            if *char == '#' {
                nr_of_squares += count_all_squares(&input, row_index, char_index);
            }
        }
    }
    return nr_of_squares;
}