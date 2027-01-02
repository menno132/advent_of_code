use std::collections::HashSet;

pub fn solve(input: String, part: u8) -> u64 {
    match part {
        1 => return part_1(input),
        2 => return part_2(input),
        _ => panic!("Only 1 or 2 are valid entries")
    }
}

fn part_1(input: String) -> u64 {
    let buttons = store_buttons(input);
    let mut possible_values = HashSet::new();
    possible_values.insert(0);
    find_all_values_limited_nr_of_presses(&mut possible_values, &buttons, 3, 0);
    return possible_values.iter().sum();
}

fn part_2(input: String) -> u64 {
    let buttons = store_buttons(input);
    let mut possible_values = HashSet::new();
    possible_values.insert(0);
    find_all_values_limited_nr_of_digits(&mut possible_values, &buttons, 4, 0);
    return possible_values.iter().sum();
}

fn find_all_values_limited_nr_of_presses(possible_values: &mut HashSet<u64>, buttons: &Vec<String>, mut nr_of_presses: u64, current_value: u64) {
    if nr_of_presses == 0 {
        return;
    }
    nr_of_presses -= 1;
    for button in buttons {
        if let Some(value) = press_button(button, current_value) {
            possible_values.insert(value);
            find_all_values_limited_nr_of_presses(possible_values, buttons, nr_of_presses, value);
        }
    }
}

fn find_all_values_limited_nr_of_digits(possible_values: &mut HashSet<u64>, buttons: &Vec<String>, nr_of_digits: usize, current_value: u64) {
    for button in buttons {
        if let Some(value) = press_button(button, current_value) {
            if value.to_string().len() <= nr_of_digits && possible_values.insert(value) {
                find_all_values_limited_nr_of_digits(possible_values, buttons, nr_of_digits, value);
            }
        }
    }
}

fn store_buttons(input: String) -> Vec<String> {
    let mut buttons = vec![];
    for button in input.split_whitespace() {
        buttons.push(button.trim_start_matches('[').trim_end_matches(']').to_owned());
    }
    return buttons;
}

fn press_button(button: &str, current_value: u64) -> Option<u64> {
    let num = |s: &str| s.parse::<u64>().expect("Failed to parse number");

    match button {
        "bksp" => return Some(current_value / 10),
        "oct" => return Some(format!("{current_value:o}").parse().unwrap()),
        t => {
            if let Some((from, to)) = t.split_once("->") {
                return Some(current_value.to_string().replace(from, to).parse().unwrap());
            } else if let Some(x) = t.strip_prefix('*') {
                return current_value.checked_mul(num(x));
            } else if let Some(x) = t.strip_prefix('/') {
                return current_value.checked_div_euclid(num(x));
            } else {
                let mut current_value = current_value.to_string();
                current_value.push_str(t);
                return Some(current_value.parse().unwrap());
            }
        }
    }
}